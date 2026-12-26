use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::device_send::send::{send, PhoneFolder, Progress};

#[derive(Default)]
struct FakePhone {
    files: BTreeMap<String, Vec<u8>>,
    discarded: Vec<String>,
    refuses: Option<&'static str>,
}

impl PhoneFolder for FakePhone {
    fn names(&mut self) -> Result<Vec<String>, String> {
        Ok(self.files.keys().cloned().collect())
    }

    fn put(&mut self, source: &mut dyn Read, path: &str) -> Result<(), String> {
        let mut content = Vec::new();
        let outcome = std::io::copy(source, &mut content);
        self.files.insert(path.into(), content);
        outcome.map_err(|error| error.to_string())?;
        self.refuses.map_or(Ok(()), |reason| Err(reason.into()))
    }

    fn discard(&mut self, path: &str) {
        self.files.remove(path);
        self.discarded.push(path.into());
    }
}

struct Drop {
    folder: tempfile::TempDir,
}

impl Drop {
    fn new() -> Self {
        Self {
            folder: tempfile::tempdir().expect("a folder"),
        }
    }

    fn file(&self, name: &str, content: &[u8]) -> PathBuf {
        let path = self.folder.path().join(name);
        fs::create_dir_all(path.parent().expect("a parent")).expect("folders");
        fs::write(&path, content).expect("a file");
        path
    }
}

fn never() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn sends_files_and_folders_and_counts_every_byte() {
    let drop = Drop::new();
    let picture = drop.file("trip.jpg", b"picture");
    drop.file("album/one.txt", b"1");
    drop.file("album/deep/two.txt", b"22");
    let mut phone = FakePhone::default();
    phone.files.insert("trip.jpg".into(), b"older".to_vec());
    let mut told = Vec::new();

    let report = send(
        &mut phone,
        &[picture, drop.folder.path().join("album")],
        &never(),
        &mut |progress| told.push(progress),
    )
    .expect("sent");

    assert_eq!(report.names, ["trip (2).jpg", "album"]);
    assert_eq!((report.sent_count, report.file_count), (3, 3));
    assert_eq!(report.arrival.files, ["trip (2).jpg"]);
    assert_eq!(report.arrival.folders, ["album"]);
    assert!(!report.stopped);
    assert_eq!(phone.files["trip.jpg"], b"older");
    assert_eq!(phone.files["trip (2).jpg"], b"picture");
    assert_eq!(phone.files["album/deep/two.txt"], b"22");
    assert!(told.is_sorted_by_key(|progress| progress.sent_bytes));
    assert_eq!(
        told.last(),
        Some(&Progress {
            sent_bytes: 10,
            total_bytes: 10
        })
    );
}

#[test]
fn stopping_removes_the_half_sent_file_and_keeps_the_finished_ones() {
    let drop = Drop::new();
    let first = drop.file("a.bin", &[1; 10]);
    let second = drop.file("b.bin", &[2; 200_000]);
    let mut phone = FakePhone::default();
    let stop = never();

    let report = send(&mut phone, &[first, second], &stop, &mut |progress| {
        if progress.sent_bytes > 10 {
            stop.store(true, Ordering::Relaxed);
        }
    })
    .expect("a report");

    assert!(report.stopped);
    assert_eq!(report.sent_count, 1);
    assert_eq!(phone.discarded, ["b.bin"]);
    assert_eq!(phone.files.keys().collect::<Vec<_>>(), ["a.bin"]);
}

#[test]
fn a_phone_that_refuses_ends_the_send_with_its_reason() {
    let drop = Drop::new();
    let file = drop.file("a.bin", b"abc");
    let mut phone = FakePhone {
        refuses: Some("No space left on device"),
        ..FakePhone::default()
    };
    let error = send(&mut phone, &[file], &never(), &mut |_| {}).expect_err("refused");
    assert_eq!(error, "No space left on device");
    assert!(phone.files.is_empty());
}

#[test]
fn an_empty_folder_and_a_missing_file_say_so() {
    let drop = Drop::new();
    let mut phone = FakePhone::default();
    let empty = send(
        &mut phone,
        &[drop.folder.path().to_path_buf()],
        &never(),
        &mut |_| {},
    );
    assert_eq!(empty, Err("There are no files in it".into()));
    let missing = send(
        &mut phone,
        &[drop.folder.path().join("gone.txt")],
        &never(),
        &mut |_| {},
    );
    assert!(missing
        .expect_err("missing")
        .starts_with("gone.txt could not be read"));
}

#[test]
fn an_empty_file_is_still_sent() {
    let drop = Drop::new();
    let file = drop.file("empty.txt", b"");
    let mut phone = FakePhone::default();
    let report = send(&mut phone, &[file], &never(), &mut |_| {}).expect("sent");
    assert_eq!(report.sent_count, 1);
    assert_eq!(phone.files["empty.txt"], b"");
}
