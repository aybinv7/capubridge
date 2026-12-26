use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use axum::http::StatusCode;

use super::helper::Helper;
use crate::device_send::{plan, FreeNames, Progress, SendReport};
use crate::nearby_send::link::PhoneLink;
use crate::nearby_send::meter::Meter;
use crate::nearby_send::reach::is_there;
use crate::nearby_send::send::{send_files, send_text};
use crate::nearby_send::trouble::Trouble;
use crate::nearby_share::{DeviceInfo, ShareIdentity};

const PATIENCE: Duration = Duration::from_secs(5);

struct Computer {
    identity: ShareIdentity,
    folder: tempfile::TempDir,
    stop: Arc<AtomicBool>,
    stalled_after: Duration,
}

impl Computer {
    fn new() -> Self {
        Self {
            identity: ShareIdentity::generate().expect("identity"),
            folder: tempfile::tempdir().expect("folder"),
            stop: Arc::default(),
            stalled_after: PATIENCE,
        }
    }

    fn file(&self, name: &str, content: &[u8]) -> PathBuf {
        let path = self.folder.path().join(name);
        fs::create_dir_all(path.parent().expect("parent")).expect("folders");
        fs::write(&path, content).expect("file");
        path
    }

    fn introduction(&self) -> DeviceInfo {
        DeviceInfo::computer("Desk".into(), self.identity.fingerprint())
    }

    async fn send(
        &self,
        helper: &Helper,
        paths: &[PathBuf],
        on_progress: &mut (dyn FnMut(Progress) + Send),
    ) -> Result<SendReport, Trouble> {
        let plan = plan(paths, &mut FreeNames::default()).expect("a plan");
        let mut link = PhoneLink::open(&self.identity, &helper.phone, PATIENCE).await?;
        let meter = Meter::new(self.stop.clone(), self.stalled_after);
        send_files(&mut link, self.introduction(), plan, meter, on_progress).await
    }
}

#[tokio::test]
async fn files_folders_and_empty_files_arrive_byte_for_byte() {
    let helper = Helper::start().await;
    let computer = Computer::new();
    let big: Vec<u8> = (0..5_000_000_u32).map(|n| (n % 251) as u8).collect();
    let picture = computer.file("été.jpg", &big);
    computer.file("Trip/day 1/a.txt", b"a");
    computer.file("Trip/empty.txt", b"");
    let mut told = Vec::new();

    let report = computer
        .send(
            &helper,
            &[picture, computer.folder.path().join("Trip")],
            &mut |progress| told.push(progress.sent_bytes),
        )
        .await
        .expect("sent");

    assert_eq!((report.sent_count, report.file_count), (3, 3));
    assert_eq!(report.names, ["été.jpg", "Trip"]);
    let files = helper.inbox.files.lock();
    assert!(files["été.jpg"] == big);
    assert_eq!(files["Trip/day 1/a.txt"], b"a");
    assert_eq!(files["Trip/empty.txt"], b"");
    assert!(told.is_sorted());
    assert_eq!(told.last(), Some(&5_000_001));
}

#[tokio::test]
async fn a_file_that_went_away_does_not_hold_back_the_others() {
    let helper = Helper::start().await;
    let computer = Computer::new();
    let paths = [
        computer.file("gone.txt", b"1"),
        computer.file("b.txt", b"2"),
    ];
    let plan = plan(&paths, &mut FreeNames::default()).expect("a plan");
    fs::remove_file(&paths[0]).expect("removed");
    let mut link = PhoneLink::open(&computer.identity, &helper.phone, PATIENCE)
        .await
        .expect("connected");
    let meter = Meter::new(computer.stop.clone(), PATIENCE);
    let report = send_files(&mut link, computer.introduction(), plan, meter, &mut |_| {})
        .await
        .expect("sent");
    assert_eq!(report.sent_count, 1);
    assert_eq!(report.unreadable, ["gone.txt"]);
}

#[tokio::test]
async fn a_text_goes_over_whole() {
    let helper = Helper::start().await;
    let computer = Computer::new();
    let mut link = PhoneLink::open(&computer.identity, &helper.phone, PATIENCE)
        .await
        .expect("connected");
    send_text(&mut link, computer.introduction(), "Salut ✓\n2".into())
        .await
        .expect("sent");
    assert_eq!(*helper.inbox.texts.lock(), ["Salut ✓\n2"]);
}

#[tokio::test]
async fn stopping_and_a_frozen_phone_both_end_the_send() {
    let helper = Helper::start().await;
    *helper.inbox.freezes.lock() = true;
    let mut computer = Computer::new();
    let paths = [computer.file("a.txt", b"1")];
    let stop = computer.stop.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(200)).await;
        stop.store(true, Ordering::Relaxed);
    });
    let report = computer.send(&helper, &paths, &mut |_| {}).await;
    assert!(report.expect("a report").stopped);

    computer.stop = Arc::default();
    computer.stalled_after = Duration::from_millis(300);
    let lost = computer.send(&helper, &paths, &mut |_| {}).await;
    assert_eq!(lost, Err(Trouble::Lost));
}

#[tokio::test]
async fn a_phone_says_why_it_takes_nothing() {
    let helper = Helper::start().await;
    let computer = Computer::new();
    let paths = [computer.file("a.txt", b"1")];
    for (status, trouble) in [
        (StatusCode::CONFLICT, Trouble::Busy),
        (StatusCode::INSUFFICIENT_STORAGE, Trouble::Full),
        (StatusCode::FORBIDDEN, Trouble::NotAllowed),
    ] {
        *helper.inbox.refuses.lock() = Some(status);
        let refused = computer.send(&helper, &paths, &mut |_| {}).await;
        assert_eq!(refused, Err(trouble));
    }
}

#[tokio::test]
async fn nothing_goes_to_another_device_at_the_phones_address() {
    let helper = Helper::start().await;
    let computer = Computer::new();
    assert!(is_there(&computer.identity, &helper.phone).await);

    let mut moved = Helper::start().await;
    moved.phone.fingerprint = helper.phone.fingerprint.clone();
    assert!(!is_there(&computer.identity, &moved.phone).await);
    let paths = [computer.file("a.txt", b"1")];
    let refused = computer.send(&moved, &paths, &mut |_| {}).await;
    assert_eq!(refused, Err(Trouble::Asleep));
    assert!(moved.inbox.files.lock().is_empty());

    let mut silent = helper.phone.clone();
    silent.port = None;
    assert!(!is_there(&computer.identity, &silent).await);
}
