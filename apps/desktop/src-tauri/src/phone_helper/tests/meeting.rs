use crate::phone_helper::meeting::{meet_command, read_answer};

const FINGERPRINT: &str = "AB";

fn printed(receives: bool) -> String {
    let fingerprint = FINGERPRINT.repeat(32);
    format!(
        "r4ge\nResult: Bundle[{{phone={{\"alias\":\"Ay's, phone}}]\",\"deviceModel\":\"24117RN76G\",\
         \"fingerprint\":\"{fingerprint}\",\"port\":53317,\"receives\":{receives}}}}}]\n"
    )
}

#[test]
fn reads_who_the_phone_is_out_of_what_the_shell_prints() {
    let met = read_answer(&printed(true)).expect("a phone");
    assert_eq!(met.fingerprint, FINGERPRINT.repeat(32));
    assert_eq!(met.name, "Ay's, phone}]");
    assert_eq!(met.model.as_deref(), Some("24117RN76G"));
    assert_eq!(met.hardware, "r4ge");
    assert!(met.receives);
    let met = read_answer(&printed(false)).expect("a phone");
    assert!(!met.receives);
}

#[test]
fn a_phone_without_the_helper_is_nobody() {
    for printed in [
        "r4ge\nError while accessing provider:com.capubridge.companion.cable\n",
        "r4ge\nResult: null\n",
        "r4ge\nResult: Bundle[{phone={\"alias\":\"x\",\"fingerprint\":\"short\"}}]\n",
        "r4ge\nResult: Bundle[{phone=}]\n",
        "",
    ] {
        assert!(read_answer(printed).is_none(), "{printed}");
    }
}

#[test]
fn a_computer_name_with_a_quote_stays_one_argument() {
    let command = meet_command(r#"{"alias":"Ay's desk"}"#);
    assert!(command.contains(r#"--arg '{"alias":"Ay'\''s desk"}' 2>&1"#));
}
