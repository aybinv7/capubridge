//! Visits the Android helper's own receiving code, run by its `RealSenderTest` or on a phone, so
//! both ends are checked against each other. The companion's README says how.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::device_send::{plan, FreeNames};
use crate::nearby_send::link::PhoneLink;
use crate::nearby_send::meter::Meter;
use crate::nearby_send::reach::is_there;
use crate::nearby_send::send::{send_files, send_text};
use crate::nearby_share::{DeviceInfo, KnownPhone, ShareIdentity};

const PATIENCE: Duration = Duration::from_secs(10);

/// What the phone's side writes down: where it listens and who it is.
#[derive(Deserialize)]
struct Invitation {
    port: u16,
    fingerprint: String,
}

/// `CAPUBRIDGE_VISIT` names a folder both sides use to find each other.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "visits the companion app's test or a phone"]
async fn visit() {
    let meeting = PathBuf::from(std::env::var("CAPUBRIDGE_VISIT").expect("CAPUBRIDGE_VISIT"));
    let identity = ShareIdentity::generate().expect("identity");
    fs::write(meeting.join("computer"), identity.fingerprint()).expect("introduced");
    let started = Instant::now();
    let invitation = loop {
        let read = fs::read(meeting.join("phone")).ok();
        if let Some(invitation) = read.and_then(|text| serde_json::from_slice(&text).ok()) {
            break invitation;
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "nobody is home"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    };
    let Invitation { port, fingerprint } = invitation;
    let phone = KnownPhone {
        fingerprint,
        name: "Phone".into(),
        model: None,
        address: std::net::Ipv4Addr::LOCALHOST.into(),
        port: Some(port),
        last_seen: 0,
        hardware: None,
    };
    let computer = || DeviceInfo::computer("Test computer".into(), identity.fingerprint());

    assert!(is_there(&identity, &phone).await);
    let stranger = ShareIdentity::generate().expect("identity");
    assert!(!is_there(&stranger, &phone).await);

    let mut link = PhoneLink::open(&identity, &phone, PATIENCE)
        .await
        .expect("connected");
    send_text(&mut link, computer(), "Salut ✓ https://example.com".into())
        .await
        .expect("the text");

    let home = tempfile::tempdir().expect("folder");
    let trip = home.path().join("Trip");
    fs::create_dir_all(trip.join("صور")).expect("folders");
    fs::write(trip.join("صور").join("رحلة.txt"), "مرحبا").expect("file");
    fs::write(trip.join("empty.txt"), b"").expect("file");
    let large: Vec<u8> = (0..40_000_000_u32).map(|n| (n % 251) as u8).collect();
    let single = home.path().join("large & 100%.bin");
    fs::write(&single, &large).expect("file");
    let planned = plan(&[trip, single.clone()], &mut FreeNames::default()).expect("a plan");
    let began = Instant::now();
    let report = send_files(
        &mut link,
        computer(),
        planned,
        Meter::new(Arc::default(), PATIENCE),
        &mut |_| {},
    )
    .await
    .expect("sent");
    println!("{} bytes in {:?}", report.total_bytes, began.elapsed());
    assert_eq!((report.sent_count, report.file_count), (3, 3));

    let stop = Arc::new(AtomicBool::new(false));
    let meter = Meter::new(stop.clone(), PATIENCE);
    let planned = plan(&[single], &mut FreeNames::default()).expect("a plan");
    let stopped = send_files(&mut link, computer(), planned, meter, &mut |progress| {
        if progress.sent_bytes > 0 {
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        }
    })
    .await
    .expect("a report");
    drop(link);
    assert!(stopped.stopped);
    fs::write(meeting.join("done"), b"").expect("said goodbye");
}
