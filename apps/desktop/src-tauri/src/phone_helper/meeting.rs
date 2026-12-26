//! One meeting with the helper of a connected phone.

use crate::commands::files::shell_escape;
use crate::device_send::AdbPhone;
use crate::nearby_share::{DeviceInfo, MetPhone};

const MEETING_POINT: &str = "content://com.capubridge.companion.cable";
const RECEIVER: &str = "com.capubridge.companion/.receive.ReceivingService";
/// The answer's place in what `content` prints around it.
const ANSWER: &str = "phone=";

/// Tells the helper who this computer is and asks who the phone is. A helper that already lets
/// this computer send is started, as some phones never start an app by themselves. `None` when
/// the phone has no helper that can be met.
pub fn meet(serial: &str, introduction: &str) -> Result<Option<MetPhone>, String> {
    let mut phone = AdbPhone::connect(serial)?;
    let answer = phone.shell(&meet_command(introduction))?;
    let Some(met) = read_answer(&answer) else {
        return Ok(None);
    };
    if met.receives {
        let started = phone.shell(&format!("am start-foreground-service -n {RECEIVER} 2>&1"))?;
        if started.contains("Error") || started.contains("Exception") {
            log::warn!(
                "[phone-helper] the helper did not start: {}",
                started.trim()
            );
        }
    }
    Ok(Some(met))
}

pub fn meet_command(introduction: &str) -> String {
    format!(
        "getprop ro.serialno; content call --uri {MEETING_POINT} --method meet --arg '{}' 2>&1",
        shell_escape(introduction)
    )
}

/// The phone's serial is on the first line, the helper's own words are after it.
pub fn read_answer(printed: &str) -> Option<MetPhone> {
    let (hardware, answer) = printed.split_once('\n')?;
    let json = &answer[answer.find(ANSWER)? + ANSWER.len()..];
    let phone = serde_json::Deserializer::from_str(json)
        .into_iter::<DeviceInfo>()
        .next()?
        .map_err(|error| log::warn!("[phone-helper] the helper's answer made no sense: {error}"))
        .ok()?;
    MetPhone::new(&phone, hardware.trim())
}
