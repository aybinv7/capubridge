use std::collections::BTreeMap;
use std::io::Read;

use serde_json::{json, Value};

use super::archive::{
    is_valid_section_name, redact_log, redact_sections, validate_sections, write_archive,
    ReportArchive,
};

fn sections() -> BTreeMap<String, Value> {
    BTreeMap::from([
        (
            "report".to_string(),
            json!({ "title": "Login token=abc fails", "description": "C:\\Users\\ana\\app" }),
        ),
        (
            "target-console".to_string(),
            json!([{ "message": "GET /api?token=secret123", "headers": { "authorization": "Bearer x" } }]),
        ),
    ])
}

#[test]
fn section_names_are_safe_file_names() {
    assert!(is_valid_section_name("failed-requests"));
    assert!(!is_valid_section_name("../escape"));
    assert!(!is_valid_section_name("Report"));
    assert!(!is_valid_section_name(""));
    assert!(!is_valid_section_name(&"a".repeat(41)));
}

#[test]
fn a_report_needs_its_report_section() {
    let mut missing = sections();
    missing.remove("report");
    assert!(validate_sections(&missing).is_err());
    assert!(validate_sections(&sections()).is_ok());
}

#[test]
fn redaction_spares_the_persons_words_but_hides_the_home_folder() {
    let mut sections = sections();
    redact_sections(&mut sections, Some("C:\\Users\\ana"));
    assert_eq!(sections["report"]["title"], "Login token=abc fails");
    assert_eq!(sections["report"]["description"], "~\\app");
    let console = sections["target-console"].to_string();
    assert!(!console.contains("secret123"), "{console}");
    assert!(!console.contains("Bearer x"), "{console}");
}

#[test]
fn log_redaction_hides_secrets_and_home_paths() {
    let log = "[warn] GET /a?token=secret123\n[info] C:/Users/ana/AppData/x";
    let redacted = redact_log(log, Some("C:\\Users\\ana"));
    assert!(!redacted.contains("secret123"), "{redacted}");
    assert!(redacted.contains("~/AppData/x"), "{redacted}");
}

#[test]
fn the_archive_holds_every_part_and_no_partial_file() {
    let dir = tempfile::tempdir().expect("temp dir");
    let destination = dir.path().join("report.zip");
    let sections = sections();
    let bytes = write_archive(
        &destination,
        &ReportArchive {
            summary: "# Report",
            sections: &sections,
            app_log: Some("log line"),
        },
    )
    .expect("archive");
    assert!(bytes > 0);
    assert!(!dir.path().join("report.zip.partial").exists());

    let file = std::fs::File::open(&destination).expect("zip");
    let mut zip = zip::ZipArchive::new(file).expect("zip archive");
    let mut names: Vec<String> = zip.file_names().map(str::to_string).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "README.md",
            "app-log.txt",
            "report.json",
            "target-console.json"
        ]
    );
    let mut readme = String::new();
    zip.by_name("README.md")
        .expect("readme")
        .read_to_string(&mut readme)
        .expect("read");
    assert_eq!(readme, "# Report");
}
