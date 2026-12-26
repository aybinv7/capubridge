use std::fs;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::device_send::{send, AdbPhone, Sender};
use crate::nearby_share::{DeviceInfo, ShareIdentity};
use crate::phone_helper::meeting::meet;

const HELPER: &str = "com.capubridge.companion";

fn receives(phone: &mut AdbPhone) -> bool {
    phone
        .shell(&format!("dumpsys activity services {HELPER}"))
        .expect("asked")
        .contains("isForeground=true")
}

fn wait_until(what: &str, within: Duration, mut done: impl FnMut() -> bool) {
    let started = Instant::now();
    while !done() {
        assert!(started.elapsed() < within, "never happened: {what}");
        std::thread::sleep(Duration::from_millis(300));
    }
    println!("{what}: {:?}", started.elapsed());
}

/// Run by hand with `CAPUBRIDGE_TEST_SERIAL` naming an emulator that has our helper, freshly
/// installed. Tap Allow on its card within a minute.
#[test]
#[ignore = "needs a connected phone with the helper, and somebody to tap Allow"]
fn one_yes_on_the_card_lets_this_computer_send_from_then_on() {
    let serial = std::env::var("CAPUBRIDGE_TEST_SERIAL").expect("CAPUBRIDGE_TEST_SERIAL");
    let identity = ShareIdentity::generate().expect("identity");
    let introduction =
        DeviceInfo::computer("Ay's desk".into(), identity.fingerprint()).introduction();
    let started = Instant::now();
    let met = meet(&serial, &introduction)
        .expect("asked")
        .expect("the helper");
    println!("met: {:?}", started.elapsed());
    assert!(!met.receives, "nobody allowed this computer yet");

    let mut phone = AdbPhone::connect(&serial).expect("connected");
    assert!(!receives(&mut phone));
    let home = tempfile::tempdir().expect("a folder");
    let file = home.path().join("first.txt");
    fs::write(&file, "content").expect("a file");
    let report = send(&mut phone, &[file], &AtomicBool::new(false), &mut |_| {}).expect("sent");
    let sender = Sender {
        computer: "Ay's desk".into(),
        introduction: Some(introduction.clone()),
    };
    assert!(phone.show(&report.arrival, &sender));
    wait_until("allowed on the phone", Duration::from_secs(60), || {
        receives(&mut phone)
    });

    phone
        .shell(&format!("am force-stop {HELPER}"))
        .expect("stopped");
    assert!(!receives(&mut phone));
    let again = meet(&serial, &introduction)
        .expect("asked")
        .expect("the helper");
    assert!(again.receives);
    assert_eq!(again.fingerprint, met.fingerprint);
    wait_until("woken again", Duration::from_secs(10), || {
        receives(&mut phone)
    });
}
