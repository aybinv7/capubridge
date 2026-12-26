//! The sends under way: how to stop one, and how the window hears about its progress.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;
use tauri::{Emitter, Webview};

use super::send::Progress;

const EVENT: &str = "capubridge:device-send";
const TELL_EVERY: Duration = Duration::from_millis(80);

#[derive(Default)]
pub struct DeviceSends(Mutex<HashMap<String, Arc<AtomicBool>>>);

impl DeviceSends {
    /// The flag that turns `true` when this send is to stop.
    pub fn begin(&self, id: &str) -> Arc<AtomicBool> {
        let stop = Arc::new(AtomicBool::new(false));
        self.0.lock().insert(id.into(), stop.clone());
        stop
    }

    pub fn end(&self, id: &str) {
        self.0.lock().remove(id);
    }

    pub fn stop(&self, id: &str) {
        if let Some(stop) = self.0.lock().get(id) {
            stop.store(true, Ordering::Relaxed);
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct SendProgress {
    id: String,
    sent_bytes: u64,
    total_bytes: u64,
}

/// Tells one view how a send is going, no more often than a screen can show.
pub struct Teller {
    webview: Webview,
    id: String,
    told: Option<Instant>,
}

impl Teller {
    pub fn new(webview: Webview, id: String) -> Self {
        Self {
            webview,
            id,
            told: None,
        }
    }

    pub fn tell(&mut self, progress: Progress) {
        let whole = progress.sent_bytes >= progress.total_bytes;
        if !whole && self.told.is_some_and(|told| told.elapsed() < TELL_EVERY) {
            return;
        }
        self.told = Some(Instant::now());
        let payload = SendProgress {
            id: self.id.clone(),
            sent_bytes: progress.sent_bytes,
            total_bytes: progress.total_bytes,
        };
        if let Err(error) = self.webview.emit_to(self.webview.label(), EVENT, payload) {
            log::debug!("[device-send] progress was not told: {error}");
        }
    }
}
