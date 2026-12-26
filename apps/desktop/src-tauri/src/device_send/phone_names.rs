//! Names for files arriving on the phone: allowed by Android, and never one that is taken.

use std::collections::HashSet;

/// Android stops at 255 bytes; this leaves room for a number.
const MAX_NAME_BYTES: usize = 240;
const MAX_EXTENSION_BYTES: usize = 16;
const FALLBACK_NAME: &str = "file";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Entry {
    File,
    Folder,
}

/// The names in use in the receiving folder. Shared storage ignores case, so this does too.
#[derive(Default)]
pub struct FreeNames {
    taken: HashSet<String>,
}

impl FreeNames {
    pub fn new(existing: impl IntoIterator<Item = String>) -> Self {
        Self {
            taken: existing
                .into_iter()
                .map(|name| name.to_lowercase())
                .collect(),
        }
    }

    /// The path for `name` inside `folder` (empty for the receiving folder itself), numbered
    /// when something is already called that. The path counts as taken from then on.
    pub fn claim(&mut self, folder: &str, name: &str, entry: Entry) -> String {
        let name = phone_name(name);
        let mut attempt = 1;
        loop {
            let candidate = numbered(&name, attempt, entry);
            let path = if folder.is_empty() {
                candidate
            } else {
                format!("{folder}/{candidate}")
            };
            if self.taken.insert(path.to_lowercase()) {
                return path;
            }
            attempt += 1;
        }
    }
}

fn phone_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '"' | '*' | '/' | ':' | '<' | '>' | '?' | '\\' | '|' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim();
    if matches!(trimmed, "" | "." | "..") {
        return FALLBACK_NAME.into();
    }
    shorten(trimmed)
}

fn shorten(name: &str) -> String {
    if name.len() <= MAX_NAME_BYTES {
        return name.into();
    }
    let (stem, extension) = split_extension(name);
    let extension = if extension.len() <= MAX_EXTENSION_BYTES {
        extension
    } else {
        ""
    };
    let room = MAX_NAME_BYTES - extension.len();
    let end = stem
        .char_indices()
        .map(|(start, c)| start + c.len_utf8())
        .take_while(|end| *end <= room)
        .last()
        .unwrap_or(0);
    format!("{}{extension}", stem[..end].trim_end())
}

/// `photo.jpg` as `photo` and `.jpg`; a leading dot does not start an extension.
fn split_extension(name: &str) -> (&str, &str) {
    match name.rfind('.') {
        Some(dot) if dot > 0 => name.split_at(dot),
        _ => (name, ""),
    }
}

/// `photo.jpg`, then `photo (2).jpg`; a folder `v1.2` becomes `v1.2 (2)`.
fn numbered(name: &str, attempt: u32, entry: Entry) -> String {
    if attempt <= 1 {
        return name.into();
    }
    let (stem, extension) = match entry {
        Entry::File => split_extension(name),
        Entry::Folder => (name, ""),
    };
    format!("{stem} ({attempt}){extension}")
}
