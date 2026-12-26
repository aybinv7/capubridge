use std::path::{Component, Path, PathBuf};

use crate::nearby_share::commands::is_web_link;
use crate::nearby_share::config::{ShareConfig, TrustedPhone};
use crate::nearby_share::file_names::{numbered, safe_relative_path};

#[test]
fn names_stay_inside_the_folder() {
    for name in [
        "../../evil.exe",
        "..\\..\\evil.exe",
        "/etc/passwd",
        "C:\\Windows\\evil.dll",
        "a/../../b.txt",
        "",
        "..",
        "file.txt:stream",
        "CON",
        "nul.txt",
        "trailing. ",
        "\u{0}\n",
    ] {
        let path = safe_relative_path(name);
        assert!(
            path.components()
                .all(|part| matches!(part, Component::Normal(_))),
            "{name:?} became {path:?}"
        );
        let text = path.to_string_lossy();
        assert!(
            !text.contains(':') && !text.ends_with(['.', ' ']),
            "{name:?} became {text:?}"
        );
    }
    assert_eq!(safe_relative_path("nul.txt"), PathBuf::from("_nul.txt"));
    assert_eq!(
        safe_relative_path("Trip/IMG 1.jpg"),
        Path::new("Trip").join("IMG 1.jpg")
    );
}

#[test]
fn long_names_keep_their_extension() {
    let path = safe_relative_path(&format!("{}.jpeg", "é".repeat(400)));
    let name = path.to_string_lossy();
    assert_eq!(name.chars().count(), 160);
    assert!(name.ends_with(".jpeg"));
}

#[test]
fn taken_names_get_a_number() {
    let photo = Path::new("folder").join("photo.jpg");
    assert_eq!(numbered(&photo, 1), photo);
    assert_eq!(
        numbered(&photo, 2),
        Path::new("folder").join("photo (2).jpg")
    );
    assert_eq!(
        numbered(Path::new("README"), 3),
        PathBuf::from("README (3)")
    );
}

#[test]
fn settings_survive_a_restart_and_damage_turns_sharing_off() {
    let dir = tempfile::tempdir().expect("folder");
    assert_eq!(ShareConfig::load(dir.path()), ShareConfig::default());

    let mut config = ShareConfig {
        enabled: true,
        ..ShareConfig::default()
    };
    for name in ["Old name", "New name"] {
        config.trust(TrustedPhone {
            fingerprint: "AB".into(),
            name: name.into(),
            trusted_at: 1,
        });
    }
    config.save(dir.path()).expect("save");
    let loaded = ShareConfig::load(dir.path());
    assert_eq!(loaded, config);
    assert_eq!(loaded.trusted.len(), 1);
    assert!(loaded.is_trusted("ab"));

    std::fs::write(dir.path().join("nearby-share.json"), "{").expect("damage");
    assert!(!ShareConfig::load(dir.path()).enabled);
}

#[test]
fn only_web_links_can_be_opened() {
    for link in [
        "https://example.com/a?b=c&d=%20#e",
        "http://192.168.1.4:8080/",
    ] {
        assert!(is_web_link(link), "{link}");
    }
    for other in [
        "file:///C:/Windows/System32/calc.exe",
        "C:\\Windows\\System32\\calc.exe",
        "calc.exe",
        "/select,C:",
        "ms-settings:privacy",
        "https://example.com/\" & calc",
        "https://",
        "",
    ] {
        assert!(!is_web_link(other), "{other}");
    }
}
