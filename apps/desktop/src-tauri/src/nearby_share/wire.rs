//! The JSON of the LocalSend protocol v2.2 (https://github.com/localsend/protocol).

use std::collections::HashMap;
use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

use super::discovery::local_networks;

pub const PROTOCOL_VERSION: &str = "2.2";
/// What the helper looks for among everything that speaks this protocol.
const COMPUTER_MODEL: &str = "Capubridge";
pub const STANDARD_PORT: u16 = 53317;

pub const REGISTER_PATH: &str = "/api/localsend/v2/register";
pub const INFO_PATH: &str = "/api/localsend/v2/info";
pub const PREPARE_PATH: &str = "/api/localsend/v2/prepare-upload";
pub const UPLOAD_PATH: &str = "/api/localsend/v2/upload";
pub const CANCEL_PATH: &str = "/api/localsend/v2/cancel";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub alias: String,
    #[serde(default)]
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device_type: Option<String>,
    #[serde(default)]
    pub fingerprint: String,
    #[serde(default = "standard_port")]
    pub port: u16,
    #[serde(default = "https")]
    pub protocol: String,
    #[serde(default)]
    pub download: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub announce: Option<bool>,
    /// Only from Capubridge's helper: whether this computer may send there, at `port`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receives: Option<bool>,
}

fn standard_port() -> u16 {
    STANDARD_PORT
}

fn https() -> String {
    "https".into()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PrepareRequest {
    pub info: DeviceInfo,
    pub files: HashMap<String, OfferedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OfferedFile {
    pub id: String,
    pub file_name: String,
    pub size: u64,
    #[serde(default)]
    pub file_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PrepareResponse {
    pub session_id: String,
    pub files: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadQuery {
    pub session_id: String,
    pub file_id: String,
    pub token: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelQuery {
    pub session_id: Option<String>,
}

/// How this computer introduces itself over ADB, where the phone cannot see its address.
#[derive(Serialize)]
struct Introduction<'a> {
    #[serde(flatten)]
    computer: &'a DeviceInfo,
    addresses: Vec<Ipv4Addr>,
}

impl DeviceInfo {
    pub fn introduction(&self) -> String {
        serde_json::to_string(&Introduction {
            computer: self,
            addresses: local_networks().into_iter().collect(),
        })
        .unwrap_or_default()
    }

    /// How this computer introduces itself when it sends. It is answered on the same connection,
    /// so the port says nothing.
    pub fn computer(name: String, fingerprint: &str) -> Self {
        Self {
            alias: name,
            version: PROTOCOL_VERSION.into(),
            device_model: Some(COMPUTER_MODEL.into()),
            device_type: Some("desktop".into()),
            fingerprint: fingerprint.into(),
            port: STANDARD_PORT,
            protocol: https(),
            download: false,
            announce: None,
            receives: None,
        }
    }
}

impl PrepareRequest {
    /// The shared text, when this is a message rather than files: LocalSend sends it whole in
    /// the preview of a single text entry and transfers nothing afterwards.
    pub fn message(&self) -> Option<&str> {
        if self.files.len() != 1 {
            return None;
        }
        self.files
            .values()
            .next()
            .filter(|file| file.file_type.starts_with("text"))
            .and_then(|file| file.preview.as_deref())
    }
}
