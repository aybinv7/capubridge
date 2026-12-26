//! One accepted share while its files arrive.

use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use tokio_util::sync::CancellationToken;

use super::desk::FileKind;
use super::listener::Peer;
use super::wire::OfferedFile;

const PROGRESS_INTERVAL: Duration = Duration::from_millis(80);

#[derive(Debug, Clone, PartialEq, Eq)]
enum FileState {
    Expected,
    Arriving,
    Saved(PathBuf),
    Failed,
}

struct TransferFile {
    offer: OfferedFile,
    token: String,
    order: usize,
    state: FileState,
}

pub struct SavedFile {
    pub path: PathBuf,
    pub size: u64,
    pub kind: FileKind,
}

struct Progress {
    received: u64,
    reported_at: Option<Instant>,
    active_at: Instant,
}

pub struct Transfer {
    pub id: String,
    pub peer: Peer,
    pub total_bytes: u64,
    pub stop: CancellationToken,
    files: Mutex<HashMap<String, TransferFile>>,
    progress: Mutex<Progress>,
}

impl Transfer {
    pub fn new(id: String, peer: Peer, offers: HashMap<String, OfferedFile>) -> Self {
        let total_bytes = offers
            .values()
            .fold(0_u64, |sum, file| sum.saturating_add(file.size));
        let mut offers: Vec<(String, OfferedFile)> = offers.into_iter().collect();
        offers.sort_by(|(_, a), (_, b)| a.file_name.cmp(&b.file_name));
        let files = offers
            .into_iter()
            .enumerate()
            .map(|(order, (file_id, offer))| {
                let file = TransferFile {
                    offer,
                    token: uuid::Uuid::new_v4().to_string(),
                    order,
                    state: FileState::Expected,
                };
                (file_id, file)
            })
            .collect();
        Self {
            id,
            peer,
            total_bytes,
            stop: CancellationToken::new(),
            files: Mutex::new(files),
            progress: Mutex::new(Progress {
                received: 0,
                reported_at: None,
                active_at: Instant::now(),
            }),
        }
    }

    pub fn tokens(&self) -> HashMap<String, String> {
        self.files
            .lock()
            .iter()
            .map(|(id, file)| (id.clone(), file.token.clone()))
            .collect()
    }

    /// Hands out the file for writing, once, to whoever has its token.
    pub fn claim(&self, file_id: &str, token: &str) -> Option<OfferedFile> {
        let mut files = self.files.lock();
        let file = files.get_mut(file_id)?;
        if file.token != token || file.state != FileState::Expected {
            return None;
        }
        file.state = FileState::Arriving;
        self.touch();
        Some(file.offer.clone())
    }

    pub fn saved(&self, file_id: &str, path: PathBuf) {
        self.settle(file_id, FileState::Saved(path));
    }

    pub fn failed(&self, file_id: &str) {
        self.settle(file_id, FileState::Failed);
    }

    fn settle(&self, file_id: &str, state: FileState) {
        if let Some(file) = self.files.lock().get_mut(file_id) {
            file.state = state;
        }
        self.touch();
    }

    /// Counts received bytes; returns the new sum when it is time to report it.
    pub fn received(&self, bytes: u64) -> Option<u64> {
        let now = Instant::now();
        let mut progress = self.progress.lock();
        progress.received = progress.received.saturating_add(bytes);
        progress.active_at = now;
        let due = progress
            .reported_at
            .is_none_or(|at| now.duration_since(at) >= PROGRESS_INTERVAL);
        if !due {
            return None;
        }
        progress.reported_at = Some(now);
        Some(progress.received)
    }

    pub fn is_settled(&self) -> bool {
        self.files
            .lock()
            .values()
            .all(|file| matches!(file.state, FileState::Saved(_) | FileState::Failed))
    }

    pub fn is_idle(&self) -> bool {
        !self
            .files
            .lock()
            .values()
            .any(|file| file.state == FileState::Arriving)
    }

    pub fn idle_for(&self) -> Duration {
        if self.is_idle() {
            self.progress.lock().active_at.elapsed()
        } else {
            Duration::ZERO
        }
    }

    fn touch(&self) {
        self.progress.lock().active_at = Instant::now();
    }

    /// The files that made it, in name order, and how many did not.
    pub fn outcome(&self) -> (Vec<SavedFile>, usize) {
        let files = self.files.lock();
        let mut ordered: Vec<&TransferFile> = files.values().collect();
        ordered.sort_by_key(|file| file.order);
        let saved: Vec<SavedFile> = ordered
            .iter()
            .filter_map(|file| match &file.state {
                FileState::Saved(path) => Some(SavedFile {
                    path: path.clone(),
                    size: file.offer.size,
                    kind: FileKind::of(&file.offer.file_type),
                }),
                _ => None,
            })
            .collect();
        let failed = ordered.len() - saved.len();
        (saved, failed)
    }
}
