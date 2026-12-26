use std::path::PathBuf;

use tauri::{State, Webview};

use super::adb_phone::AdbPhone;
use super::arrival_card::{Arrival, Sender};
use super::send::{send, SendReport};
use super::sends::{DeviceSends, Teller};
use crate::blocking::run_blocking;
use crate::nearby_share::{computer_name, NearbyShare};

/// Copies files and folders into the phone's Downloads and shows them there. Progress goes to
/// the asking view.
#[tauri::command]
pub async fn device_send_files(
    webview: Webview,
    sends: State<'_, DeviceSends>,
    share: State<'_, NearbyShare>,
    id: String,
    serial: String,
    paths: Vec<PathBuf>,
) -> Result<SendReport, String> {
    let sender = Sender {
        computer: computer_name(),
        introduction: share.introduction().await,
    };
    let stop = sends.begin(&id);
    let mut teller = Teller::new(webview, id.clone());
    let outcome = run_blocking(move || {
        let mut phone = AdbPhone::connect(&serial)?;
        let mut report = send(&mut phone, &paths, &stop, &mut |progress| {
            teller.tell(progress);
        })?;
        if !report.arrival.is_empty() {
            report.shown_on_phone = !report.stopped && phone.show(&report.arrival, &sender);
            hand_over_later(serial, report.arrival.clone(), report.shown_on_phone);
        }
        Ok(report)
    })
    .await;
    sends.end(&id);
    outcome?
}

#[tauri::command]
pub async fn device_send_stop(sends: State<'_, DeviceSends>, id: String) -> Result<(), String> {
    sends.stop(&id);
    Ok(())
}

/// Takes about a second on the phone, which nobody should wait for.
fn hand_over_later(serial: String, arrival: Arrival, to_helper: bool) {
    tauri::async_runtime::spawn_blocking(move || {
        let done =
            AdbPhone::connect(&serial).and_then(|mut phone| phone.hand_over(&arrival, to_helper));
        if let Err(error) = done {
            log::warn!("[device-send] the phone was not told about new files: {error}");
        }
    });
}
