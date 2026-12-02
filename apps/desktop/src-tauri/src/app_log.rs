//! Capubridge's own log: written in every build to the app log folder, so a report can carry
//! what went wrong on a user's machine. One active file plus one rotated file are kept.

use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind};

pub const LOG_FILE_NAME: &str = "capubridge";
const MAX_LOG_FILE_BYTES: u128 = 1024 * 1024;

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    let mut targets = vec![Target::new(TargetKind::LogDir {
        file_name: Some(LOG_FILE_NAME.into()),
    })];
    if cfg!(debug_assertions) {
        targets.push(Target::new(TargetKind::Stdout));
    }
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .targets(targets)
        .max_file_size(MAX_LOG_FILE_BYTES)
        .rotation_strategy(RotationStrategy::KeepSome(2))
        .level(log::LevelFilter::Info)
        .level_for("adb_client", log::LevelFilter::Off)
        .build()
}

/// The last `max_bytes` of the log, oldest line first, starting on a whole line. The rotated
/// file fills in when the active one is shorter than asked. Empty when nothing was logged yet.
pub fn read_tail<R: Runtime>(app: &AppHandle<R>, max_bytes: u64) -> Result<String, String> {
    let dir = app
        .path()
        .app_log_dir()
        .map_err(|error| format!("Cannot find the log folder: {error}"))?;
    let active = dir.join(format!("{LOG_FILE_NAME}.log"));
    let active_text = tail_of(&active, max_bytes)?;
    let room = max_bytes.saturating_sub(active_text.len() as u64);
    if room == 0 {
        return Ok(active_text);
    }
    let Some(rotated) = newest_rotated(&dir) else {
        return Ok(active_text);
    };
    let rotated_text = tail_of(&rotated, room)?;
    Ok(format!("{rotated_text}{active_text}"))
}

fn tail_of(path: &Path, max_bytes: u64) -> Result<String, String> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(String::new()),
        Err(error) => return Err(format!("Cannot open {}: {error}", path.display())),
    };
    let length = file
        .metadata()
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?
        .len();
    let start = length.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let mut bytes = Vec::with_capacity((length - start) as usize);
    file.read_to_end(&mut bytes)
        .map_err(|error| format!("Cannot read {}: {error}", path.display()))?;
    let text = String::from_utf8_lossy(&bytes);
    if start == 0 {
        return Ok(text.into_owned());
    }
    Ok(match text.find('\n') {
        Some(index) => text[index + 1..].to_string(),
        None => String::new(),
    })
}

fn newest_rotated(dir: &Path) -> Option<PathBuf> {
    let prefix = format!("{LOG_FILE_NAME}_");
    fs::read_dir(dir)
        .ok()?
        .filter_map(|entry| entry.ok())
        .filter(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            name.starts_with(&prefix) && name.ends_with(".log")
        })
        .max_by_key(|entry| entry.metadata().and_then(|meta| meta.modified()).ok())
        .map(|entry| entry.path())
}

#[cfg(test)]
mod tests {
    use super::tail_of;
    use std::io::Write;

    #[test]
    fn tail_starts_on_a_whole_line() {
        let dir = tempfile::tempdir().expect("temp dir");
        let path = dir.path().join("capubridge.log");
        let mut file = std::fs::File::create(&path).expect("log file");
        write!(file, "first line\nsecond line\nthird\n").expect("write");
        assert_eq!(tail_of(&path, 14).expect("tail"), "third\n");
        assert_eq!(
            tail_of(&path, 1000).expect("tail"),
            "first line\nsecond line\nthird\n"
        );
    }

    #[test]
    fn a_missing_log_is_empty() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert_eq!(
            tail_of(&dir.path().join("none.log"), 100).expect("tail"),
            ""
        );
    }
}
