//! Works out what a drop contains: every file, where it goes on the phone, and how big it is.

use std::fs;
use std::path::{Path, PathBuf};

use super::phone_names::{Entry, FreeNames};

const MAX_FILES: usize = 10_000;

#[derive(Debug, PartialEq, Eq)]
pub struct PlannedFile {
    pub source: PathBuf,
    /// The path inside the receiving folder, with `/` between the parts.
    pub target: String,
    pub size: u64,
}

#[derive(Debug, Default)]
pub struct Plan {
    pub files: Vec<PlannedFile>,
    /// What was dropped, under the names it gets on the phone.
    pub names: Vec<String>,
    pub total_bytes: u64,
}

/// Folders keep their structure. Links inside them are left out, as they may lead anywhere.
pub fn plan(sources: &[PathBuf], free: &mut FreeNames) -> Result<Plan, String> {
    let mut plan = Plan::default();
    for source in sources {
        let details = fs::metadata(source).map_err(|error| unreadable(source, &error))?;
        let name = name_of(source);
        if details.is_dir() {
            let target = free.claim("", &name, Entry::Folder);
            plan.names.push(target.clone());
            plan.add_folder(source.clone(), target, free)?;
        } else {
            let target = free.claim("", &name, Entry::File);
            plan.names.push(target.clone());
            plan.add_file(source.clone(), target, details.len())?;
        }
    }
    if plan.files.is_empty() {
        return Err("There are no files in it".into());
    }
    Ok(plan)
}

impl Plan {
    fn add_file(&mut self, source: PathBuf, target: String, size: u64) -> Result<(), String> {
        if self.files.len() >= MAX_FILES {
            return Err(format!("That is more than {MAX_FILES} files"));
        }
        self.total_bytes += size;
        self.files.push(PlannedFile {
            source,
            target,
            size,
        });
        Ok(())
    }

    fn add_folder(
        &mut self,
        source: PathBuf,
        target: String,
        free: &mut FreeNames,
    ) -> Result<(), String> {
        let mut folders = vec![(source, target)];
        while let Some((source, target)) = folders.pop() {
            let mut entries = fs::read_dir(&source)
                .and_then(|entries| entries.collect::<Result<Vec<_>, _>>())
                .map_err(|error| unreadable(&source, &error))?;
            entries.sort_by_key(fs::DirEntry::file_name);
            for entry in entries {
                let path = entry.path();
                let details = entry
                    .metadata()
                    .map_err(|error| unreadable(&path, &error))?;
                let name = name_of(&path);
                if details.is_dir() {
                    folders.push((path, free.claim(&target, &name, Entry::Folder)));
                } else if details.is_file() {
                    let place = free.claim(&target, &name, Entry::File);
                    self.add_file(path, place, details.len())?;
                }
            }
        }
        Ok(())
    }
}

pub fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.to_string_lossy().into_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

fn unreadable(path: &Path, error: &std::io::Error) -> String {
    format!("{} could not be read: {error}", name_of(path))
}
