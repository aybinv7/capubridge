use std::time::Duration;

use hyper::StatusCode;

use super::bench::Bench;
use super::phone::Phone;
use crate::nearby_share::desk::{CloseReason, ShareEvent};
use crate::nearby_share::routes::Timing;

fn reason(event: ShareEvent) -> CloseReason {
    match event {
        ShareEvent::Closed { reason, .. } => reason,
        other => panic!("expected the share to close, got {other:?}"),
    }
}

#[tokio::test]
async fn a_declined_share_saves_nothing() {
    let mut bench = Bench::start().await;
    let phone = bench.phone();
    let offer = phone.offer(&[("a.bin", "application/octet-stream", b"abc")]);
    let sending = tokio::spawn(async move { phone.prepare(&offer).await.0 });
    let (id, _) = bench.offered().await;
    assert!(bench.receiver.answer(&id, false));
    assert_eq!(sending.await.expect("sending"), StatusCode::FORBIDDEN);
    assert_eq!(reason(bench.event().await), CloseReason::Declined);
    assert!(bench.file_names().is_empty());
}

#[tokio::test]
async fn an_unanswered_share_expires() {
    let mut bench = Bench::with_timing(Timing {
        answer: Duration::from_millis(100),
        ..Timing::default()
    })
    .await;
    let phone = bench.phone();
    let (status, _) = phone.prepare(&phone.message("hello")).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    bench.offered().await;
    assert_eq!(reason(bench.event().await), CloseReason::Expired);
    assert!(bench.copied().is_empty());
}

#[tokio::test]
async fn a_phone_that_hangs_up_takes_its_question_back() {
    let mut bench = Bench::start().await;
    let phone = bench.phone();
    let offer = phone.message("hello");
    let sending = tokio::spawn(async move { phone.prepare(&offer).await });
    let (id, _) = bench.offered().await;
    sending.abort();
    assert_eq!(reason(bench.event().await), CloseReason::CancelledByPhone);
    assert!(!bench.receiver.answer(&id, true));
}

#[tokio::test]
async fn a_phone_cannot_borrow_the_name_of_a_trusted_one() {
    let mut bench = Bench::start().await;
    let trusted = bench.trusted_phone();
    let stranger = bench.phone();
    let mut offer = stranger.message("hello");
    offer.info.fingerprint = trusted.identity.fingerprint().into();
    assert_eq!(stranger.prepare(&offer).await.0, StatusCode::FORBIDDEN);

    let nameless = Phone::anonymous(bench.receiver.port(), bench.identity.fingerprint());
    let mut offer = nameless.message("hello");
    offer.info.fingerprint = trusted.identity.fingerprint().into();
    let sending = tokio::spawn(async move { nameless.prepare(&offer).await.0 });
    let (id, needs_answer) = bench.offered().await;
    assert!(needs_answer);
    assert_eq!(bench.receiver.waiting_fingerprint(&id), None);
    bench.receiver.answer(&id, false);
    assert_eq!(sending.await.expect("sending"), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn another_phone_cannot_upload_into_a_share() {
    let bench = Bench::start().await;
    let phone = bench.trusted_phone();
    let thief = bench.trusted_phone();
    let accepted = phone
        .prepare(&phone.offer(&[("a.bin", "application/octet-stream", b"abc")]))
        .await
        .1
        .expect("accepted");
    assert_eq!(
        thief.upload(&accepted, "f0", b"xyz").await,
        StatusCode::FORBIDDEN
    );
    let wrong = phone
        .upload_with(&accepted.session_id, "f0", "wrong", b"abc")
        .await;
    assert_eq!(wrong, StatusCode::FORBIDDEN);
    assert_eq!(phone.upload(&accepted, "f0", b"abc").await, StatusCode::OK);
    assert_eq!(
        phone.upload(&accepted, "f0", b"abc").await,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn damaged_or_oversized_files_leave_nothing_behind() {
    let mut bench = Bench::start().await;
    let phone = bench.trusted_phone();
    let mut offer = phone.offer(&[
        ("long.bin", "application/octet-stream", b"abc"),
        ("wrong.bin", "application/octet-stream", b"abc"),
        ("short.bin", "application/octet-stream", b"abc"),
    ]);
    offer.files.get_mut("f1").expect("file").sha256 = Some("0".repeat(64));
    let accepted = phone.prepare(&offer).await.1.expect("accepted");
    bench.offered().await;
    assert_eq!(
        phone.upload(&accepted, "f0", b"abcdef").await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        phone.upload(&accepted, "f1", b"abc").await,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    assert_eq!(
        phone.upload(&accepted, "f2", b"a").await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(reason(bench.event().await), CloseReason::Failed);
    assert!(bench.file_names().is_empty());
}

#[tokio::test]
async fn cancelling_on_the_phone_keeps_what_already_arrived() {
    let mut bench = Bench::start().await;
    let phone = bench.trusted_phone();
    let offer = phone.offer(&[
        ("a.bin", "application/octet-stream", b"abc"),
        ("b.bin", "application/octet-stream", b"abc"),
    ]);
    let accepted = phone.prepare(&offer).await.1.expect("accepted");
    bench.offered().await;
    phone.upload(&accepted, "f0", b"abc").await;
    phone.cancel(Some(&accepted.session_id)).await;
    let ShareEvent::Arrived {
        files,
        failed_count,
        ..
    } = bench.event().await
    else {
        panic!("expected what arrived");
    };
    assert_eq!((files.len(), failed_count), (1, 1));
    assert_eq!(
        phone.upload(&accepted, "f1", b"abc").await,
        StatusCode::FORBIDDEN
    );
}

#[tokio::test]
async fn a_quiet_share_ends_by_itself() {
    let mut bench = Bench::with_timing(Timing {
        idle: Duration::from_millis(150),
        ..Timing::default()
    })
    .await;
    let phone = bench.trusted_phone();
    phone
        .prepare(&phone.offer(&[("a.bin", "application/octet-stream", b"abc")]))
        .await;
    bench.offered().await;
    assert_eq!(reason(bench.event().await), CloseReason::Expired);
}

#[tokio::test]
async fn a_phone_refuses_a_computer_it_does_not_know() {
    let bench = Bench::start().await;
    let phone = Phone::new(bench.receiver.port(), &"0".repeat(64));
    assert!(phone.connect().await.is_err());
}
