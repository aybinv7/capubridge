//! Writes one file to disk while it arrives. It only appears under its real name once it is
//! complete, and never replaces a file that is already there.

use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;
use tokio::io::{AsyncWriteExt, BufWriter};

use super::file_names::{numbered, safe_relative_path};
use super::identity::hex_upper;

const WRITE_BUFFER_BYTES: usize = 1024 * 1024;
const MAX_NAME_ATTEMPTS: u32 = 10_000;

#[derive(Debug, PartialEq, Eq)]
pub enum FileProblem {
    TooLong,
    Incomplete,
    Checksum,
    Disk(String),
}

pub struct IncomingFile {
    destination: PathBuf,
    writer: BufWriter<tokio::fs::File>,
    partial: NamedTempFile,
    expected_bytes: u64,
    expected_sha256: Option<String>,
    hasher: Option<Sha256>,
    written: u64,
}

impl IncomingFile {
    pub async fn create(
        folder: &Path,
        name: &str,
        expected_bytes: u64,
        expected_sha256: Option<String>,
    ) -> Result<Self, FileProblem> {
        let destination = folder.join(safe_relative_path(name));
        let parent = destination.parent().unwrap_or(folder).to_path_buf();
        let (partial, file) = blocking(move || {
            std::fs::create_dir_all(&parent)?;
            let partial = tempfile::Builder::new()
                .prefix(".capubridge-")
                .suffix(".part")
                .tempfile_in(&parent)?;
            let file = partial.reopen()?;
            Ok((partial, file))
        })
        .await?;
        Ok(Self {
            destination,
            partial,
            writer: BufWriter::with_capacity(WRITE_BUFFER_BYTES, tokio::fs::File::from_std(file)),
            expected_bytes,
            hasher: expected_sha256.as_ref().map(|_| Sha256::new()),
            expected_sha256,
            written: 0,
        })
    }

    pub async fn write(&mut self, chunk: &[u8]) -> Result<(), FileProblem> {
        self.written += chunk.len() as u64;
        if self.written > self.expected_bytes {
            return Err(FileProblem::TooLong);
        }
        if let Some(hasher) = &mut self.hasher {
            hasher.update(chunk);
        }
        self.writer
            .write_all(chunk)
            .await
            .map_err(|e| FileProblem::Disk(e.to_string()))
    }

    /// Checks size and checksum, then gives the file its name, adding a number when taken.
    pub async fn finish(mut self) -> Result<PathBuf, FileProblem> {
        if self.written != self.expected_bytes {
            return Err(FileProblem::Incomplete);
        }
        if let (Some(expected), Some(hasher)) = (&self.expected_sha256, self.hasher.take()) {
            if !hex_upper(&hasher.finalize()).eq_ignore_ascii_case(expected) {
                return Err(FileProblem::Checksum);
            }
        }
        self.writer
            .flush()
            .await
            .map_err(|e| FileProblem::Disk(e.to_string()))?;
        self.writer
            .get_ref()
            .sync_all()
            .await
            .map_err(|e| FileProblem::Disk(e.to_string()))?;
        drop(self.writer);
        let (partial, destination) = (self.partial, self.destination);
        blocking(move || name_without_replacing(partial, &destination)).await
    }
}

fn name_without_replacing(
    mut partial: NamedTempFile,
    destination: &Path,
) -> std::io::Result<PathBuf> {
    for attempt in 1..=MAX_NAME_ATTEMPTS {
        let candidate = numbered(destination, attempt);
        match partial.persist_noclobber(&candidate) {
            Ok(_) => return Ok(candidate),
            Err(refused) if refused.error.kind() == std::io::ErrorKind::AlreadyExists => {
                partial = refused.file;
            }
            Err(refused) => return Err(refused.error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "too many files have this name",
    ))
}

async fn blocking<T, F>(task: F) -> Result<T, FileProblem>
where
    F: FnOnce() -> std::io::Result<T> + Send + 'static,
    T: Send + 'static,
{
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|e| FileProblem::Disk(e.to_string()))?
        .map_err(|e| FileProblem::Disk(e.to_string()))
}
