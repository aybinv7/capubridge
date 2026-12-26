//! The receiver's link to the running app: events to the main window, the system clipboard
//! and the remembered phones.

use std::sync::Arc;

use arboard::{Clipboard, ImageData};
use parking_lot::Mutex;
use tauri::{AppHandle, Emitter, Manager, UserAttentionType};

use super::config::ShareConfig;
use super::desk::{ClipboardContent, ShareDesk, ShareEvent};
use super::listener::Peer;
use super::phones::known_phone;
use super::wire::DeviceInfo;

const EVENT: &str = "capubridge:nearby-share";
const PHONES_EVENT: &str = "capubridge:nearby-phones";
const MAIN_WINDOW: &str = "main";

pub struct AppDesk {
    pub app: AppHandle,
    pub config: Arc<Mutex<ShareConfig>>,
}

/// Writes the settings to the app's folder.
pub fn save_config(app: &AppHandle, config: &Mutex<ShareConfig>) -> Result<(), String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("There is no settings folder: {e}"))?;
    config.lock().save(&dir)
}

/// Lets the window know that there are other phones to send to, or none.
pub fn tell_phones_changed(app: &AppHandle) {
    if let Err(error) = app.emit_to(MAIN_WINDOW, PHONES_EVENT, ()) {
        log::warn!("[nearby-share] the window was not told: {error}");
    }
}

impl AppDesk {
    fn phones_changed(&self) {
        if let Err(error) = save_config(&self.app, &self.config) {
            log::warn!("[nearby-share] {error}");
        }
        tell_phones_changed(&self.app);
    }
}

impl ShareDesk for AppDesk {
    fn emit(&self, event: ShareEvent) {
        let wants_answer = matches!(
            event,
            ShareEvent::Offered {
                needs_answer: true,
                ..
            }
        );
        if wants_answer {
            if let Some(window) = self.app.get_webview_window(MAIN_WINDOW) {
                if let Err(error) =
                    window.request_user_attention(Some(UserAttentionType::Informational))
                {
                    log::debug!("[nearby-share] could not ask for attention: {error}");
                }
            }
        }
        if let Err(error) = self.app.emit_to(MAIN_WINDOW, EVENT, event) {
            log::warn!("[nearby-share] the window was not told: {error}");
        }
    }

    fn copy(&self, content: ClipboardContent) -> Result<(), String> {
        let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
        match content {
            ClipboardContent::Text(text) => clipboard.set_text(text),
            ClipboardContent::File(path) => clipboard.set().file_list(&[path]),
            ClipboardContent::Picture(picture) => {
                let pixels = picture.into_rgba8();
                clipboard.set_image(ImageData {
                    width: pixels.width() as usize,
                    height: pixels.height() as usize,
                    bytes: pixels.into_raw().into(),
                })
            }
        }
        .map_err(|e| e.to_string())
    }

    fn is_trusted(&self, fingerprint: &str) -> bool {
        self.config.lock().is_trusted(fingerprint)
    }

    fn met(&self, peer: &Peer, info: &DeviceInfo) {
        if let Some(phone) = known_phone(peer, info) {
            self.config.lock().met(phone);
            self.phones_changed();
        }
    }

    fn introduced(&self, peer: &Peer, info: &DeviceInfo) -> bool {
        let known =
            known_phone(peer, info).is_some_and(|phone| self.config.lock().introduced(phone));
        if known {
            self.phones_changed();
        }
        known
    }
}
