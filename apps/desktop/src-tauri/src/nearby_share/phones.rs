//! The phones this computer knows, as opposed to the ones that merely talk to it.

use std::time::{SystemTime, UNIX_EPOCH};

use super::config::KnownPhone;
use super::listener::Peer;
use super::wire::DeviceInfo;

const MAX_NAME_CHARS: usize = 80;
/// A SHA-256 in hex.
const FINGERPRINT_CHARS: usize = 64;

/// What to remember of a phone, or `None` when the connection did not prove who it is.
pub fn known_phone(peer: &Peer, info: &DeviceInfo) -> Option<KnownPhone> {
    let fingerprint = peer.fingerprint.clone()?;
    Some(KnownPhone {
        fingerprint,
        name: name_of(info),
        model: info.device_model.as_deref().map(short),
        address: peer.ip,
        port: (info.receives == Some(true)).then_some(info.port),
        last_seen: now_ms(),
        hardware: None,
    })
}

/// A phone whose helper was asked over ADB who it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetPhone {
    pub fingerprint: String,
    pub name: String,
    pub model: Option<String>,
    /// The handset's own serial, which tells that a connected device is this phone.
    pub hardware: String,
    /// Whether its owner lets this computer send there.
    pub receives: bool,
}

impl MetPhone {
    pub fn new(info: &DeviceInfo, hardware: &str) -> Option<Self> {
        let is_fingerprint = info.fingerprint.len() == FINGERPRINT_CHARS
            && info.fingerprint.chars().all(|c| c.is_ascii_hexdigit());
        (is_fingerprint && !hardware.is_empty()).then(|| Self {
            fingerprint: info.fingerprint.clone(),
            name: name_of(info),
            model: info.device_model.as_deref().map(short),
            hardware: hardware.into(),
            receives: info.receives == Some(true),
        })
    }
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis() as u64)
}

fn name_of(info: &DeviceInfo) -> String {
    let name = short(&info.alias);
    if name.is_empty() {
        "Phone".into()
    } else {
        name
    }
}

fn short(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME_CHARS)
        .collect::<String>()
        .trim()
        .to_string()
}
