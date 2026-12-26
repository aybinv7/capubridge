use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use tauri::{State, Webview};

use super::clipboard::{self, Copied};
use super::link::PhoneLink;
use super::meter::Meter;
use super::reach::{self, PhoneView, PATIENCE};
use super::send;
use super::trouble::Trouble;
use crate::blocking::run_blocking;
use crate::device_send::{plan, DeviceSends, FreeNames, SendReport, Teller};
use crate::nearby_share::{computer_name, DeviceInfo, KnownPhone, NearbyShare, ShareIdentity};

/// Phones pause for a moment when they change networks, so this is not too strict.
const STALLED_AFTER: Duration = Duration::from_secs(30);

/// The phones that let this computer send. `look` also checks which of them are there.
#[tauri::command]
pub async fn nearby_phones(
    share: State<'_, NearbyShare>,
    look: bool,
) -> Result<Vec<PhoneView>, String> {
    Ok(reach::phones(&share, look).await)
}

/// Copies files and folders into the Downloads of a phone. Progress goes to the asking view.
#[tauri::command]
pub async fn nearby_phone_send_files(
    webview: Webview,
    sends: State<'_, DeviceSends>,
    share: State<'_, NearbyShare>,
    id: String,
    fingerprint: String,
    paths: Vec<PathBuf>,
) -> Result<SendReport, String> {
    let (identity, phone) = destination(&share, &fingerprint)?;
    let planned = run_blocking(move || plan(&paths, &mut FreeNames::default())).await??;
    let stop = sends.begin(&id);
    let mut teller = Teller::new(webview, id.clone());
    let sending = async {
        let mut link = PhoneLink::open(&identity, &phone, PATIENCE).await?;
        let meter = Meter::new(stop.clone(), STALLED_AFTER);
        send::send_files(
            &mut link,
            introduction(&identity),
            planned,
            meter,
            &mut |progress| teller.tell(progress),
        )
        .await
    };
    let outcome = sending.await;
    sends.end(&id);
    if outcome.is_ok() {
        share.seen(&fingerprint);
    }
    Ok(outcome?)
}

/// Puts a text on the phone's clipboard.
#[tauri::command]
pub async fn nearby_phone_send_text(
    share: State<'_, NearbyShare>,
    fingerprint: String,
    text: String,
) -> Result<(), String> {
    let (identity, phone) = destination(&share, &fingerprint)?;
    let mut link = PhoneLink::open(&identity, &phone, PATIENCE).await?;
    send::send_text(&mut link, introduction(&identity), text).await?;
    share.seen(&fingerprint);
    Ok(())
}

/// What was last copied on this computer. A copied picture is saved first, so it can be sent.
#[tauri::command]
pub async fn copied_on_this_computer() -> Result<Copied, String> {
    run_blocking(clipboard::copied).await?
}

fn destination(
    share: &NearbyShare,
    fingerprint: &str,
) -> Result<(Arc<ShareIdentity>, KnownPhone), Trouble> {
    let identity = share.identity().ok_or(Trouble::SharingOff)?;
    let phone = share
        .phones()
        .into_iter()
        .find(|phone| phone.fingerprint.eq_ignore_ascii_case(fingerprint))
        .ok_or(Trouble::NotAllowed)?;
    Ok((identity, phone))
}

fn introduction(identity: &ShareIdentity) -> DeviceInfo {
    DeviceInfo::computer(computer_name(), identity.fingerprint())
}
