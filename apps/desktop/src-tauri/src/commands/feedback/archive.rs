use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;
use zip::write::{SimpleFileOptions, ZipWriter};

use crate::mcp::redaction::{redact_text, redact_value};

/// The section a report always has: the person's own words and the environment, never redacted.
pub const REPORT_SECTION: &str = "report";
pub const MAX_SECTIONS: usize = 16;
pub const MAX_SECTIONS_BYTES: usize = 8 * 1024 * 1024;
const HOME_PLACEHOLDER: &str = "~";

pub struct ReportArchive<'a> {
    pub summary: &'a str,
    pub sections: &'a BTreeMap<String, Value>,
    pub app_log: Option<&'a str>,
}

/// Lowercase words joined by dashes, so a section name is always a safe file name.
pub fn is_valid_section_name(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some('a'..='z'))
        && name.len() <= 40
        && chars.all(|c| matches!(c, 'a'..='z' | '0'..='9' | '-'))
}

pub fn validate_sections(sections: &BTreeMap<String, Value>) -> Result<(), String> {
    if !sections.contains_key(REPORT_SECTION) {
        return Err("A report needs its \"report\" section".to_string());
    }
    if sections.len() > MAX_SECTIONS {
        return Err(format!("A report holds at most {MAX_SECTIONS} sections"));
    }
    if let Some(name) = sections.keys().find(|name| !is_valid_section_name(name)) {
        return Err(format!("\"{name}\" is not a valid section name"));
    }
    Ok(())
}

/// Hides secrets in every section but the person's own words, and the home folder everywhere.
pub fn redact_sections(sections: &mut BTreeMap<String, Value>, home: Option<&str>) {
    for (name, value) in sections.iter_mut() {
        if name != REPORT_SECTION {
            redact_value(value);
        }
        if let Some(home) = home {
            replace_home_in_value(value, home);
        }
    }
}

pub fn redact_log(text: &str, home: Option<&str>) -> String {
    let redacted = text.lines().map(redact_text).collect::<Vec<_>>().join("\n");
    match home {
        Some(home) => replace_home(&redacted, home),
        None => redacted,
    }
}

fn replace_home(text: &str, home: &str) -> String {
    if home.len() < 4 {
        return text.to_string();
    }
    let forward = home.replace('\\', "/");
    text.replace(home, HOME_PLACEHOLDER)
        .replace(&forward, HOME_PLACEHOLDER)
}

fn replace_home_in_value(value: &mut Value, home: &str) {
    match value {
        Value::String(text) => *text = replace_home(text, home),
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| replace_home_in_value(item, home)),
        Value::Object(object) => object
            .values_mut()
            .for_each(|item| replace_home_in_value(item, home)),
        _ => {}
    }
}

/// Writes the report next to `destination` first and moves it in place once complete, so a
/// failed save never leaves a half-written zip under the chosen name. Returns its size.
pub fn write_archive(destination: &Path, archive: &ReportArchive) -> Result<u64, String> {
    let partial = partial_path(destination);
    let result = write_zip(&partial, archive).and_then(|()| {
        fs::rename(&partial, destination)
            .map_err(|error| format!("Cannot move the report in place: {error}"))
    });
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result?;
    fs::metadata(destination)
        .map(|meta| meta.len())
        .map_err(|error| format!("Cannot read the saved report: {error}"))
}

fn partial_path(destination: &Path) -> PathBuf {
    let mut name = destination
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_default();
    name.push(".partial");
    destination.with_file_name(name)
}

fn write_zip(path: &Path, archive: &ReportArchive) -> Result<(), String> {
    let file =
        fs::File::create(path).map_err(|error| format!("Cannot create the report: {error}"))?;
    let mut zip = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut add = |name: &str, bytes: &[u8]| -> Result<(), String> {
        zip.start_file(name, options)
            .map_err(|error| format!("Cannot add {name} to the report: {error}"))?;
        zip.write_all(bytes)
            .map_err(|error| format!("Cannot write {name} into the report: {error}"))
    };

    add("README.md", archive.summary.as_bytes())?;
    for (name, value) in archive.sections {
        let json = serde_json::to_vec_pretty(value)
            .map_err(|error| format!("Cannot encode the {name} section: {error}"))?;
        add(&format!("{name}.json"), &json)?;
    }
    if let Some(log) = archive.app_log {
        add("app-log.txt", log.as_bytes())?;
    }
    zip.finish()
        .map_err(|error| format!("Cannot finish the report: {error}"))?;
    Ok(())
}
