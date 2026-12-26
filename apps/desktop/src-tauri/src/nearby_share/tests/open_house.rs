//! The computer's side of the companion app's `RealReceiverTest`: a real receiver that the
//! app's own network code visits, so both ends of the protocol are checked against each other.

use std::path::PathBuf;
use std::time::Duration;

use tokio_util::sync::CancellationToken;

use super::bench::Bench;
use crate::nearby_share::desk::{ClipboardContent, CloseReason, ShareEvent};
use crate::nearby_share::discovery::Discovery;
use crate::nearby_share::routes::Timing;
use crate::nearby_share::wire::DeviceInfo;

const VISIT: Duration = Duration::from_secs(150);

/// Run by hand together with the companion app's test; the companion's README says how.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "waits for the companion app's test to visit"]
async fn open_house() {
    let invitation = PathBuf::from(
        std::env::var("CAPUBRIDGE_OPEN_HOUSE").expect("CAPUBRIDGE_OPEN_HOUSE names a file"),
    );
    let mut bench = Bench::with_timing(Timing::default()).await;
    bench.wait = VISIT;
    let discovery = Discovery::bind_to(introduction(&bench), 0).expect("discovery");
    let port = discovery.port();
    let stop = CancellationToken::new();
    tokio::spawn(discovery.run(stop.clone()));
    std::fs::write(&invitation, port.to_string()).expect("invitation");

    let result = tokio::spawn(async move { receive_everything(&mut bench).await }).await;
    stop.cancel();
    std::fs::remove_file(&invitation).expect("invitation taken back");
    result.expect("the whole visit went well");
}

fn introduction(bench: &Bench) -> DeviceInfo {
    DeviceInfo {
        port: bench.receiver.port(),
        ..DeviceInfo::computer("Test computer".into(), bench.identity.fingerprint())
    }
}

async fn receive_everything(bench: &mut Bench) {
    answer(bench, true).await;
    match bench.event().await {
        ShareEvent::Arrived { text, .. } => {
            assert_eq!(text.as_deref(), Some("Salut ✓ https://example.com"));
        }
        other => panic!("expected the text, got {other:?}"),
    }
    assert!(matches!(
        bench.copied().as_slice(),
        [ClipboardContent::Text(_)]
    ));

    answer(bench, true).await;
    assert_eq!(arrived(bench).await, (3, 0));
    let read = |name: &str| std::fs::read(bench.folder.path().join(name)).expect("saved file");
    assert_eq!(read("note été.txt"), "été".as_bytes());
    let large = read("large.bin");
    assert_eq!(large.len(), 24 * 1024 * 1024);
    assert!(large
        .iter()
        .enumerate()
        .all(|(index, byte)| usize::from(*byte) == index % 251));
    assert!(read("empty.bin").is_empty());

    answer(bench, false).await;
    assert_eq!(closed(bench).await, CloseReason::Declined);

    let _unanswered = bench.offered().await;
    assert_eq!(closed(bench).await, CloseReason::CancelledByPhone);

    answer(bench, true).await;
    assert_eq!(arrived(bench).await, (1, 1));
    assert_eq!(
        bench.file_names(),
        ["empty.bin", "large.bin", "note été (2).txt", "note été.txt"]
    );
}

async fn answer(bench: &mut Bench, accept: bool) {
    let (id, needs_answer) = bench.offered().await;
    assert!(needs_answer);
    assert!(bench.receiver.answer(&id, accept));
}

async fn arrived(bench: &mut Bench) -> (usize, usize) {
    match bench.event().await {
        ShareEvent::Arrived {
            files,
            failed_count,
            ..
        } => (files.len(), failed_count),
        other => panic!("expected files, got {other:?}"),
    }
}

async fn closed(bench: &mut Bench) -> CloseReason {
    match bench.event().await {
        ShareEvent::Closed { reason, .. } => reason,
        other => panic!("expected the end, got {other:?}"),
    }
}
