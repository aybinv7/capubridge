//! Where reports are sent: the Capuchoo server named by `CAPUBRIDGE_REPORT_URL`, read at run time
//! (`.env.local` in development) and otherwise baked in at build time. Without it, sending is off
//! and reports can only be saved as a file.

use std::fs;
use std::path::Path;
use std::time::Duration;

use reqwest::{StatusCode, Url};
use serde::Serialize;
use tauri::{AppHandle, Manager, Runtime};

use super::capuchoo::ReportSegment;

pub const REPORT_URL_ENV: &str = "CAPUBRIDGE_REPORT_URL";
const SEGMENTS_PATH: &str = "api/recording/segments";
const RECORDING_HEADER: &str = "x-capuchoo-recording";
const DEVICE_ID_FILE: &str = "report-device-id";
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(45);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackUploadTarget {
    pub configured: bool,
    /// The server's host, shown as "Send to …"; never the full address.
    pub host: Option<String>,
    /// Why sending is off, in words the dialog can show; null when it is on.
    pub reason: Option<String>,
}

fn configured_value() -> Option<String> {
    std::env::var(REPORT_URL_ENV)
        .ok()
        .or_else(|| option_env!("CAPUBRIDGE_REPORT_URL").map(str::to_string))
        .filter(|value| !value.trim().is_empty())
}

/// The server to send to: https anywhere, plain http only to this machine.
pub fn server_url() -> Option<Url> {
    parse_server_url(&configured_value()?)
}

pub fn parse_server_url(raw: &str) -> Option<Url> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let with_slash = if trimmed.ends_with('/') {
        trimmed.to_string()
    } else {
        format!("{trimmed}/")
    };
    let url = Url::parse(&with_slash).ok()?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
    match url.scheme() {
        "https" => Some(url),
        "http" if local => Some(url),
        _ => None,
    }
}

pub fn target() -> FeedbackUploadTarget {
    target_for(configured_value().as_deref())
}

pub fn target_for(value: Option<&str>) -> FeedbackUploadTarget {
    let Some(value) = value else {
        return FeedbackUploadTarget {
            configured: false,
            host: None,
            reason: Some(format!("{REPORT_URL_ENV} is not set for this build")),
        };
    };
    match parse_server_url(value) {
        Some(url) => FeedbackUploadTarget {
            configured: true,
            host: url.host_str().map(str::to_string),
            reason: None,
        },
        None => FeedbackUploadTarget {
            configured: false,
            host: None,
            reason: Some(format!(
                "{REPORT_URL_ENV} must be an https address (plain http only for localhost)"
            )),
        },
    }
}

/// Says at startup where reports go, or why they cannot be sent, so the log answers it.
pub fn log_target() {
    let target = target();
    match (&target.host, &target.reason) {
        (Some(host), _) => log::info!("[feedback] reports are sent to {host}"),
        (None, Some(reason)) => log::warn!("[feedback] sending reports is off: {reason}"),
        (None, None) => log::warn!("[feedback] sending reports is off"),
    }
}

/// A random id for this installation, kept across runs, with nothing about the machine in it.
pub fn device_id<R: Runtime>(app: &AppHandle<R>) -> Result<String, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Cannot find the app data folder: {error}"))?;
    read_or_create_device_id(&dir)
}

pub fn read_or_create_device_id(dir: &Path) -> Result<String, String> {
    let path = dir.join(DEVICE_ID_FILE);
    if let Ok(existing) = fs::read_to_string(&path) {
        let existing = existing.trim();
        if uuid::Uuid::parse_str(existing).is_ok() {
            return Ok(existing.to_string());
        }
    }
    let id = uuid::Uuid::new_v4().to_string();
    fs::create_dir_all(dir)
        .map_err(|error| format!("Cannot create the app data folder: {error}"))?;
    fs::write(&path, &id).map_err(|error| format!("Cannot keep the device id: {error}"))?;
    Ok(id)
}

fn status_message(status: StatusCode, app_id: &str, retry_after: Option<&str>) -> String {
    match status {
        StatusCode::NOT_FOUND => format!(
            "The report server has no app \"{app_id}\". Create it in Capuchoo, or save the report as a file."
        ),
        StatusCode::TOO_MANY_REQUESTS => match retry_after {
            Some(seconds) => format!("Too many reports at once; try again in {seconds} s"),
            None => "Too many reports at once; try again in a minute".to_string(),
        },
        StatusCode::PAYLOAD_TOO_LARGE => {
            "The report is too large to send; turn off some attachments".to_string()
        }
        StatusCode::SERVICE_UNAVAILABLE => "The report server is busy; try again shortly".to_string(),
        status if status.is_client_error() => {
            format!("The report server refused the report ({status})")
        }
        status => format!("The report server failed ({status})"),
    }
}

pub async fn send_segment(
    server: &Url,
    app_id: &str,
    segment: &ReportSegment,
) -> Result<(), String> {
    let endpoint = server
        .join(SEGMENTS_PATH)
        .map_err(|error| format!("Invalid report server address: {error}"))?;
    let client = reqwest::Client::builder()
        .timeout(UPLOAD_TIMEOUT)
        .build()
        .map_err(|error| format!("Cannot prepare the upload: {error}"))?;
    let response = client
        .post(endpoint)
        .header(reqwest::header::CONTENT_TYPE, "application/octet-stream")
        .header(RECORDING_HEADER, &segment.header)
        .body(segment.body.clone())
        .send()
        .await
        .map_err(|error| {
            if error.is_timeout() {
                "The report server did not answer in time".to_string()
            } else if error.is_connect() {
                "Cannot reach the report server; check the connection".to_string()
            } else {
                format!("Could not send the report: {error}")
            }
        })?;
    let status = response.status();
    if status.is_success() {
        return Ok(());
    }
    let retry_after = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    Err(status_message(status, app_id, retry_after.as_deref()))
}

#[cfg(test)]
pub(super) fn status_message_for_test(status: u16, retry_after: Option<&str>) -> String {
    status_message(
        StatusCode::from_u16(status).expect("status"),
        "com.capubridge.io",
        retry_after,
    )
}
