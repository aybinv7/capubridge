use tauri::{AppHandle, State};

use super::meeting::meet;
use crate::blocking::run_blocking;
use crate::nearby_share::NearbyShare;

/// Gets this computer and the helper of a connected phone to know each other. `false` when the
/// phone has no helper, or sharing is off here.
#[tauri::command]
pub async fn phone_helper_meet(
    app: AppHandle,
    share: State<'_, NearbyShare>,
    serial: String,
) -> Result<bool, String> {
    let Some(introduction) = share.introduction().await else {
        return Ok(false);
    };
    let Some(met) = run_blocking(move || meet(&serial, &introduction)).await?? else {
        return Ok(false);
    };
    share.met_over_adb(&app, met)?;
    Ok(true)
}
