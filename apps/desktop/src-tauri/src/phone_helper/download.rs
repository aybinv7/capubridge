//! Where people get the helper: a link, and the same link as a QR code for the phone's camera.

use serde::Serialize;

use crate::commands::wireless::{encode_qr, QrMatrix};

/// Always the newest release: each one carries the helper under this name, see `Releases.md`.
const LINK: &str =
    "https://github.com/aybinv7/capubridge/releases/latest/download/capubridge-android.apk";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HelperDownload {
    pub link: String,
    pub qr: QrMatrix,
}

pub fn helper_download() -> Result<HelperDownload, String> {
    Ok(HelperDownload {
        link: LINK.into(),
        qr: encode_qr(LINK)?,
    })
}
