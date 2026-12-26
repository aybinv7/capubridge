use tauri::{AppHandle, State};

use super::service::{NearbyShare, ShareStatus};
use crate::blocking::run_blocking;

#[tauri::command]
pub async fn nearby_share_status(
    app: AppHandle,
    share: State<'_, NearbyShare>,
) -> Result<ShareStatus, String> {
    share.status(&app).await
}

#[tauri::command]
pub async fn nearby_share_set_enabled(
    app: AppHandle,
    share: State<'_, NearbyShare>,
    enabled: bool,
) -> Result<ShareStatus, String> {
    share.set_enabled(&app, enabled).await?;
    share.status(&app).await
}

/// Accepts or declines a share. `trust_as` is the name to remember the phone by when it should
/// not ask again. `false` when the share was no longer waiting.
#[tauri::command]
pub async fn nearby_share_answer(
    app: AppHandle,
    share: State<'_, NearbyShare>,
    id: String,
    accept: bool,
    trust_as: Option<String>,
) -> Result<bool, String> {
    share.answer(&app, &id, accept, trust_as).await
}

#[tauri::command]
pub async fn nearby_share_cancel(share: State<'_, NearbyShare>, id: String) -> Result<(), String> {
    share.cancel(&id).await;
    Ok(())
}

#[tauri::command]
pub async fn nearby_share_forget(
    app: AppHandle,
    share: State<'_, NearbyShare>,
    fingerprint: String,
) -> Result<ShareStatus, String> {
    share.forget(&app, &fingerprint)?;
    share.status(&app).await
}

/// Opens the folder shares are saved in, creating it when nothing arrived yet.
#[tauri::command]
pub async fn nearby_share_open_folder(
    app: AppHandle,
    share: State<'_, NearbyShare>,
) -> Result<(), String> {
    let folder = share.status(&app).await?.folder;
    run_blocking(move || {
        std::fs::create_dir_all(&folder)
            .map_err(|e| format!("The folder could not be created: {e}"))?;
        open_with_system(&folder)
    })
    .await?
}

/// Opens a shared web link in the default browser. Only `http` and `https` are let through, so
/// a shared text can never start a program.
#[tauri::command]
pub async fn nearby_share_open_link(url: String) -> Result<(), String> {
    if !is_web_link(&url) {
        return Err("Only web links can be opened".into());
    }
    run_blocking(move || open_with_system(&url)).await?
}

pub(super) fn is_web_link(url: &str) -> bool {
    let allowed =
        |c: char| c.is_ascii_graphic() && !matches!(c, '"' | '<' | '>' | '\\' | '^' | '`');
    url.chars().all(allowed)
        && url.parse::<http::Uri>().is_ok_and(|uri| {
            matches!(uri.scheme_str(), Some("http" | "https")) && uri.host().is_some()
        })
}

fn open_with_system(target: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let opener = "explorer";
    #[cfg(target_os = "macos")]
    let opener = "open";
    #[cfg(target_os = "linux")]
    let opener = "xdg-open";
    std::process::Command::new(opener)
        .arg(target)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("It could not be opened: {e}"))
}
