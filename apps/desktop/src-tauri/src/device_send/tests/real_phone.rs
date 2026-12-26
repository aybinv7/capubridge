use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::commands::adb::get_adb_device;
use crate::device_send::adb_phone::AdbPhone;
use crate::device_send::arrival_card::Sender;
use crate::device_send::send::send;
use crate::nearby_share::{DeviceInfo, ShareIdentity};
use adb_client::ADBDeviceExt;

const FOLDER: &str = "capubridge send's test";

fn shell(serial: &str, command: &str) -> String {
    let mut output = Vec::new();
    get_adb_device(serial)
        .expect("the phone")
        .shell_command(&command, Some(&mut output), None)
        .expect("a shell");
    String::from_utf8_lossy(&output).trim().to_string()
}

/// Run by hand with `CAPUBRIDGE_TEST_SERIAL` naming an emulator: it writes to its Downloads.
#[test]
#[ignore = "needs a connected phone"]
fn sends_to_a_real_phone_and_stops_cleanly() {
    let serial = std::env::var("CAPUBRIDGE_TEST_SERIAL").expect("CAPUBRIDGE_TEST_SERIAL");
    let quoted = format!("'/sdcard/Download/{}'", FOLDER.replace('\'', "'\\''"));
    assert_eq!(shell(&serial, &format!("ls -d {quoted} 2>/dev/null")), "");

    let home = tempfile::tempdir().expect("a folder");
    let source = home.path().join(FOLDER);
    fs::create_dir_all(source.join("صور")).expect("folders");
    fs::write(source.join("صور").join("رحلة.txt"), "مرحبا").expect("a file");
    fs::write(source.join("empty.txt"), b"").expect("a file");
    let big: Vec<u8> = (0..40_000_000_u32)
        .map(|n| (n.wrapping_mul(2_654_435_761) >> 24) as u8)
        .collect();
    fs::write(source.join("big.bin"), &big).expect("a file");

    let mut phone = AdbPhone::connect(&serial).expect("connected");
    let started = Instant::now();
    let report = send(
        &mut phone,
        &[source.clone()],
        &AtomicBool::new(false),
        &mut |_| {},
    )
    .expect("sent");
    println!("{} bytes in {:?}", report.total_bytes, started.elapsed());
    assert_eq!((report.sent_count, report.file_count), (3, 3));
    assert_eq!(report.names, [FOLDER]);
    let sizes = shell(
        &serial,
        &format!("cd {quoted} && stat -c '%s' big.bin empty.txt 'صور/رحلة.txt'"),
    );
    assert_eq!(sizes.lines().collect::<Vec<_>>(), ["40000000", "0", "10"]);

    let stop = AtomicBool::new(false);
    let stopped = send(&mut phone, &[source.join("big.bin")], &stop, &mut |at| {
        if at.sent_bytes > 8_000_000 {
            stop.store(true, Ordering::Relaxed);
        }
    })
    .expect("a report");
    assert!(stopped.stopped);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(
        shell(&serial, "ls /sdcard/Download/big.bin 2>/dev/null"),
        ""
    );
}

/// Run by hand like the test above, on an emulator that has our helper.
#[test]
#[ignore = "needs a connected phone with the helper"]
fn the_helper_shows_what_arrived_and_may_open_it() {
    let serial = std::env::var("CAPUBRIDGE_TEST_SERIAL").expect("CAPUBRIDGE_TEST_SERIAL");
    let home = tempfile::tempdir().expect("a folder");
    let names = ["it's été.txt", "second.txt"];
    let paths = names.map(|name| home.path().join(name));
    for path in &paths {
        fs::write(path, "content").expect("a file");
    }
    let mut phone = AdbPhone::connect(&serial).expect("connected");
    let report = send(&mut phone, &paths, &AtomicBool::new(false), &mut |_| {}).expect("sent");
    let started = Instant::now();
    let identity = ShareIdentity::generate().expect("identity");
    let info = DeviceInfo::computer("Ay's desk".into(), identity.fingerprint());
    let sender = Sender {
        computer: "Ay's desk".into(),
        introduction: Some(info.introduction()),
    };
    assert!(phone.show(&report.arrival, &sender));
    println!("the card took {:?}", started.elapsed());
    phone.hand_over(&report.arrival, true).expect("handed over");
    println!("everything took {:?}", started.elapsed());

    let owned = shell(
        &serial,
        "content query --uri content://media/external/file --projection _display_name \
         --where \"owner_package_name='com.capubridge.companion'\"",
    );
    for name in &report.names {
        assert!(owned.contains(name), "{name} is not in {owned}");
    }
}
