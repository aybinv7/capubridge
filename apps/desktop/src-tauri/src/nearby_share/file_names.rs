//! Turns the file names a phone sends into paths that stay inside the receiving folder.

use std::path::{Path, PathBuf};

const MAX_COMPONENT_CHARS: usize = 160;
const MAX_FOLDERS: usize = 6;
const FALLBACK_NAME: &str = "file";
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A relative path made only of safe names. Shared folders keep their structure; `..`, drives,
/// device names and characters Windows gives a meaning to are removed.
pub fn safe_relative_path(name: &str) -> PathBuf {
    let mut parts: Vec<String> = name
        .split(['/', '\\'])
        .filter(|part| !matches!(part.trim(), "" | "." | ".."))
        .map(safe_component)
        .collect();
    if parts.is_empty() {
        parts.push(FALLBACK_NAME.into());
    }
    let extra = parts.len().saturating_sub(MAX_FOLDERS + 1);
    parts.drain(..extra);
    parts.iter().collect()
}

fn safe_component(part: &str) -> String {
    let cleaned: String = part
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_end_matches(['.', ' ']);
    if trimmed.is_empty() {
        return FALLBACK_NAME.into();
    }
    let shortened = shorten(trimmed);
    let stem = shortened.split('.').next().unwrap_or_default().trim();
    if RESERVED.iter().any(|name| name.eq_ignore_ascii_case(stem)) {
        return format!("_{shortened}");
    }
    shortened
}

fn shorten(name: &str) -> String {
    let length = name.chars().count();
    if length <= MAX_COMPONENT_CHARS {
        return name.into();
    }
    let extension = Path::new(name)
        .extension()
        .and_then(|extension| extension.to_str())
        .filter(|extension| extension.chars().count() <= 12)
        .map(|extension| format!(".{extension}"))
        .unwrap_or_default();
    let keep = MAX_COMPONENT_CHARS - extension.chars().count();
    let stem: String = name.chars().take(keep).collect();
    format!("{}{extension}", stem.trim_end_matches(['.', ' ']))
}

/// `photo.jpg`, then `photo (2).jpg`, `photo (3).jpg`…
pub fn numbered(path: &Path, attempt: u32) -> PathBuf {
    if attempt <= 1 {
        return path.to_path_buf();
    }
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_else(|| FALLBACK_NAME.into());
    let name = match path.extension() {
        Some(extension) => format!("{stem} ({attempt}).{}", extension.to_string_lossy()),
        None => format!("{stem} ({attempt})"),
    };
    path.with_file_name(name)
}
