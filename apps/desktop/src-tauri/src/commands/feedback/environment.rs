use serde::Serialize;
use tauri::{AppHandle, Runtime};

/// Facts about this computer and this Capubridge build, with no path or user name in them.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedbackEnvironment {
    pub app_version: String,
    pub os: String,
    pub os_version: Option<String>,
    pub arch: String,
    pub webview_version: Option<String>,
    pub debug_build: bool,
}

pub fn collect<R: Runtime>(app: &AppHandle<R>) -> FeedbackEnvironment {
    FeedbackEnvironment {
        app_version: app.package_info().version.to_string(),
        os: std::env::consts::OS.to_string(),
        os_version: sysinfo::System::long_os_version(),
        arch: std::env::consts::ARCH.to_string(),
        webview_version: tauri::webview_version().ok(),
        debug_build: cfg!(debug_assertions),
    }
}
