//! "Report a problem": the environment a report describes, the zip it is saved as, and the
//! Capuchoo session it is sent as.

mod archive;
mod capuchoo;
mod environment;
#[cfg(test)]
mod tests;
mod upload;
#[cfg(test)]
mod upload_tests;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::app_log;
use crate::blocking::run_blocking;
use archive::{
    redact_log, redact_sections, validate_sections, write_archive, ReportArchive,
    MAX_SECTIONS_BYTES,
};
use capuchoo::{build_segment, SessionIdentity};
pub use environment::FeedbackEnvironment;
pub use upload::{log_target as log_upload_target, FeedbackUploadTarget};

const APP_LOG_TAIL_BYTES: u64 = 512 * 1024;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackReportInput {
    pub path: String,
    pub summary: String,
    pub sections: BTreeMap<String, Value>,
    pub include_app_log: bool,
    pub redact: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackUploadInput {
    pub sections: BTreeMap<String, Value>,
    pub include_app_log: bool,
    pub redact: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackSaveResult {
    pub path: String,
    pub bytes: u64,
    pub app_log_included: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackUploadResult {
    /// The Capuchoo session id, which is the report's reference.
    pub session_id: String,
    pub host: Option<String>,
    pub bytes: usize,
    /// Optional parts left out so the report fits the server's limit.
    pub dropped: Vec<String>,
}

/// Sections and log tail after validation and, when asked, redaction: the same for a save and a send.
struct PreparedReport {
    sections: BTreeMap<String, Value>,
    app_log: Option<String>,
}

fn prepare(
    app: &AppHandle,
    mut sections: BTreeMap<String, Value>,
    include_app_log: bool,
    redact: bool,
) -> Result<PreparedReport, String> {
    validate_sections(&sections)?;
    let encoded = serde_json::to_vec(&sections)
        .map_err(|error| format!("Cannot read the report sections: {error}"))?
        .len();
    if encoded > MAX_SECTIONS_BYTES {
        return Err(format!(
            "The report is too large ({encoded} bytes); turn off some attachments"
        ));
    }
    let home = app
        .path()
        .home_dir()
        .ok()
        .map(|dir| dir.to_string_lossy().into_owned());
    let home = home.as_deref();
    let app_log = if include_app_log {
        let tail = app_log::read_tail(app, APP_LOG_TAIL_BYTES)?;
        Some(if redact {
            redact_log(&tail, home)
        } else {
            tail
        })
    } else {
        None
    };
    if redact {
        redact_sections(&mut sections, home);
    }
    Ok(PreparedReport { sections, app_log })
}

#[tauri::command]
pub async fn feedback_environment(app: AppHandle) -> Result<FeedbackEnvironment, String> {
    run_blocking(move || environment::collect(&app)).await
}

#[tauri::command]
pub async fn feedback_upload_target() -> FeedbackUploadTarget {
    upload::target()
}

#[tauri::command]
pub async fn feedback_save_report(
    app: AppHandle,
    report: FeedbackReportInput,
) -> Result<FeedbackSaveResult, String> {
    run_blocking(move || save_report(&app, report)).await?
}

fn save_report(app: &AppHandle, report: FeedbackReportInput) -> Result<FeedbackSaveResult, String> {
    let destination = PathBuf::from(&report.path);
    if destination.file_name().is_none() {
        return Err("Choose a file to save the report to".to_string());
    }
    let prepared = prepare(app, report.sections, report.include_app_log, report.redact)?;
    let bytes = write_archive(
        &destination,
        &ReportArchive {
            summary: &report.summary,
            sections: &prepared.sections,
            app_log: prepared.app_log.as_deref(),
        },
    )?;
    log::info!("[feedback] report saved ({bytes} bytes)");
    Ok(FeedbackSaveResult {
        path: report.path,
        bytes,
        app_log_included: prepared.app_log.is_some(),
    })
}

#[tauri::command]
pub async fn feedback_upload_report(
    app: AppHandle,
    report: FeedbackUploadInput,
) -> Result<FeedbackUploadResult, String> {
    let server = upload::server_url().ok_or_else(|| {
        let reason = upload::target().reason.unwrap_or_default();
        format!("Sending is off: {reason}. Save the report as a file instead.")
    })?;
    let app_id = app.config().identifier.clone();
    let prepare_app = app.clone();
    let (segment, session_id) = run_blocking(move || {
        let prepared = prepare(
            &prepare_app,
            report.sections,
            report.include_app_log,
            report.redact,
        )?;
        let environment = environment::collect(&prepare_app);
        let device_id = upload::device_id(&prepare_app)?;
        let session_id = uuid::Uuid::new_v4().to_string();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| error.to_string())?
            .as_millis() as i64;
        let segment = build_segment(
            &SessionIdentity {
                session_id: &session_id,
                app_id: &prepare_app.config().identifier,
                device_id: &device_id,
                version: &environment.app_version,
                os_version: environment.os_version.as_deref(),
                webview: environment.webview_version.as_deref(),
            },
            &prepared.sections,
            prepared.app_log.as_deref(),
            now,
        )?;
        Ok::<_, String>((segment, session_id))
    })
    .await??;

    if let Err(error) = upload::send_segment(&server, &app_id, &segment).await {
        log::warn!("[feedback] report not sent: {error}");
        return Err(error);
    }
    log::info!(
        "[feedback] report sent ({} bytes, {} events)",
        segment.body.len(),
        segment.events
    );
    Ok(FeedbackUploadResult {
        session_id,
        host: server.host_str().map(str::to_string),
        bytes: segment.body.len(),
        dropped: segment.dropped,
    })
}
