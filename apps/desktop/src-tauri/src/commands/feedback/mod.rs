//! "Report a problem": the environment a report describes, and the zip it is saved as.

mod archive;
mod environment;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::app_log;
use crate::blocking::run_blocking;
use archive::{
    redact_log, redact_sections, validate_sections, write_archive, ReportArchive,
    MAX_SECTIONS_BYTES,
};
pub use environment::FeedbackEnvironment;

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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackSaveResult {
    pub path: String,
    pub bytes: u64,
    pub app_log_included: bool,
}

#[tauri::command]
pub async fn feedback_environment(app: AppHandle) -> Result<FeedbackEnvironment, String> {
    run_blocking(move || environment::collect(&app)).await
}

#[tauri::command]
pub async fn feedback_save_report(
    app: AppHandle,
    report: FeedbackReportInput,
) -> Result<FeedbackSaveResult, String> {
    run_blocking(move || save_report(&app, report)).await?
}

fn save_report(app: &AppHandle, report: FeedbackReportInput) -> Result<FeedbackSaveResult, String> {
    let FeedbackReportInput {
        path,
        summary,
        mut sections,
        include_app_log,
        redact,
    } = report;
    validate_sections(&sections)?;
    let encoded = serde_json::to_vec(&sections)
        .map_err(|error| format!("Cannot read the report sections: {error}"))?
        .len();
    if encoded > MAX_SECTIONS_BYTES {
        return Err(format!(
            "The report is too large ({encoded} bytes); turn off some attachments"
        ));
    }
    let destination = PathBuf::from(&path);
    if destination.file_name().is_none() {
        return Err("Choose a file to save the report to".to_string());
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

    let bytes = write_archive(
        &destination,
        &ReportArchive {
            summary: &summary,
            sections: &sections,
            app_log: app_log.as_deref(),
        },
    )?;
    log::info!("[feedback] report saved ({bytes} bytes)");
    Ok(FeedbackSaveResult {
        path,
        bytes,
        app_log_included: app_log.is_some(),
    })
}
