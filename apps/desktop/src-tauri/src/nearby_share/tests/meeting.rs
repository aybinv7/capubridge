use crate::nearby_share::config::{KnownPhone, ShareConfig, TrustedPhone};
use crate::nearby_share::{DeviceInfo, MetPhone};

fn met(key: &str, receives: bool) -> MetPhone {
    let info = DeviceInfo {
        receives: Some(receives),
        ..DeviceInfo::computer("Redmi".into(), &key.repeat(64))
    };
    MetPhone::new(&info, "r4ge").expect("a phone")
}

fn heard_from(key: &str) -> KnownPhone {
    KnownPhone {
        fingerprint: key.repeat(64),
        name: "Redmi Note".into(),
        model: Some("24117RN76G".into()),
        address: [192, 168, 1, 77].into(),
        port: Some(53317),
        last_seen: 9,
        hardware: None,
    }
}

#[test]
fn a_phone_met_over_adb_can_be_sent_to_once_it_says_where_it_is() {
    let mut config = ShareConfig::default();
    assert!(!config.introduced(heard_from("A")));
    config.met_over_adb(met("A", false), 5);
    assert_eq!(config.phones[0].port, None);

    assert!(config.introduced(heard_from("a")));
    assert_eq!(config.phones.len(), 1);
    assert_eq!(config.phones[0].port, Some(53317));
    assert_eq!(config.phones[0].hardware.as_deref(), Some("r4ge"));
}

#[test]
fn meeting_a_known_phone_keeps_where_it_is_for_as_long_as_it_receives() {
    let mut config = ShareConfig {
        phones: vec![heard_from("A")],
        ..ShareConfig::default()
    };
    config.met_over_adb(met("A", true), 20);
    let known = config.phones[0].clone();
    assert_eq!((known.port, known.last_seen), (Some(53317), 9));
    config.met(heard_from("A"));
    assert_eq!(config.phones[0].hardware.as_deref(), Some("r4ge"));
    config.met_over_adb(met("A", false), 20);
    assert_eq!(config.phones[0].port, None);
}

#[test]
fn a_helper_that_was_installed_anew_replaces_the_old_one() {
    let mut config = ShareConfig::default();
    config.met_over_adb(met("A", false), 5);
    config.trust(TrustedPhone {
        fingerprint: "A".repeat(64),
        name: "Redmi".into(),
        trusted_at: 5,
    });
    config.met_over_adb(met("B", false), 6);
    let known: Vec<_> = config.phones.iter().map(|p| &p.fingerprint[..1]).collect();
    assert_eq!(known, ["B"]);
    assert!(config.trusted.is_empty());
}

#[test]
fn settings_from_before_phones_were_met_over_adb_still_load() {
    let folder = tempfile::tempdir().expect("folder");
    let config = ShareConfig {
        enabled: true,
        phones: vec![heard_from("A")],
        ..ShareConfig::default()
    };
    config.save(folder.path()).expect("saved");
    let file = folder.path().join("nearby-share.json");
    let text = std::fs::read_to_string(&file).expect("read");
    let mut json: serde_json::Value = serde_json::from_str(&text).expect("json");
    let phone = json["phones"][0].as_object_mut().expect("a phone");
    assert!(phone.remove("hardware").is_some());
    std::fs::write(&file, json.to_string()).expect("written");
    assert_eq!(ShareConfig::load(folder.path()), config);
}
