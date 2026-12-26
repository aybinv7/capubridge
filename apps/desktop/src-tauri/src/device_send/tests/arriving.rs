use crate::device_send::arrival_card::{was_shown, Arrival, Sender};

fn sender(computer: &str) -> Sender {
    Sender {
        computer: computer.into(),
        introduction: None,
    }
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| (*name).into()).collect()
}

#[test]
fn commands_survive_names_with_quotes() {
    let arrival = Arrival {
        files: names(&["it's \"a\", té.jpg"]),
        folders: Vec::new(),
    };
    let show = arrival.show_command(&sender("Ay's desk"));
    assert!(show.contains(r"--es computer 'Ay'\''s desk'"));
    assert!(show.contains(r#"--es files '["it'\''s \"a\", té.jpg"]'"#));
    assert!(show.ends_with("--es folders '[]' --ei more 0"));
    let known = Sender {
        introduction: Some(r#"{"alias":"Ay's desk"}"#.into()),
        ..sender("Ay's desk")
    };
    assert!(arrival
        .show_command(&known)
        .ends_with(r#"--ei more 0 --es introduction '{"alias":"Ay'\''s desk"}'"#));
    let index = arrival.index_command();
    assert!(index.ends_with(r#"--arg '/storage/emulated/0/Download/it'\''s "a", té.jpg'"#));
    let hand_over = arrival.hand_over_command().expect("a command");
    assert!(hand_over.contains(r#"_display_name IN ('\''it'\'''\''s "a", té.jpg'\'')'"#));
}

#[test]
fn a_large_drop_lists_some_and_counts_the_rest() {
    let arrival = Arrival {
        files: (0..80).map(|n| format!("{n}.jpg")).collect(),
        folders: names(&["Trip"]),
    };
    let show = arrival.show_command(&sender("Desk"));
    assert!(show.contains("\"48.jpg\"]") && !show.contains("\"49.jpg\""));
    assert!(show.ends_with("--ei more 31"));
    assert!(arrival
        .index_command()
        .ends_with("'/storage/emulated/0/Download'"));
    let folder = Arrival {
        folders: names(&["Trip"]),
        ..Arrival::default()
    };
    assert_eq!(folder.hand_over_command(), None);
}

#[test]
fn a_phone_without_the_helper_shows_nothing() {
    assert!(was_shown(
        "Starting: Intent { cmp=com.capubridge.companion/.arrivals.FromCable }"
    ));
    assert!(was_shown(
        "Starting: Intent { }\nWarning: Activity not started, intent has been delivered"
    ));
    assert!(!was_shown(
        "Starting: Intent { }\nError type 3\nError: Activity class {} does not exist."
    ));
    assert!(!was_shown("java.lang.SecurityException: Permission Denial"));
}
