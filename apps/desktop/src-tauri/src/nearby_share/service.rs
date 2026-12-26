//! Sharing as the app sees it: on or off, and which phones are trusted.

use std::path::PathBuf;
use std::sync::Arc;

use parking_lot::Mutex;
use serde::Serialize;
use tauri::{AppHandle, Manager};

use super::app_desk::{save_config, tell_phones_changed, AppDesk};
use super::config::{KnownPhone, ShareConfig, TrustedPhone};
use super::identity::ShareIdentity;
use super::phones::{now_ms, MetPhone};
use super::receiver::{Receiver, ReceiverOptions, PORTS};
use super::routes::Timing;
use super::wire::STANDARD_PORT;

const FOLDER_NAME: &str = "Capubridge";

#[derive(Default)]
pub struct NearbyShare {
    config: Arc<Mutex<ShareConfig>>,
    receiver: tokio::sync::Mutex<Option<Receiver>>,
    problem: Mutex<Option<String>>,
    identity: Mutex<Option<Arc<ShareIdentity>>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareStatus {
    pub enabled: bool,
    pub listening: bool,
    pub name: String,
    pub folder: String,
    /// `false` when another app holds the usual port; phones then rely on the network search.
    pub usual_port: bool,
    pub problem: Option<String>,
    pub trusted: Vec<TrustedPhone>,
}

impl NearbyShare {
    /// Reads the settings. Runs before the window can change them.
    pub fn load(&self, app: &AppHandle) {
        match app.path().app_config_dir() {
            Ok(dir) => *self.config.lock() = ShareConfig::load(&dir),
            Err(error) => log::warn!("[nearby-share] no settings folder: {error}"),
        }
    }

    /// Starts receiving when it was left on.
    pub async fn resume(&self, app: &AppHandle) {
        let enabled = self.config.lock().enabled;
        if enabled {
            self.start(app).await;
        }
    }

    pub async fn set_enabled(&self, app: &AppHandle, enabled: bool) -> Result<(), String> {
        self.config.lock().enabled = enabled;
        self.save(app)?;
        if enabled {
            self.start(app).await;
        } else {
            if let Some(receiver) = self.receiver.lock().await.take() {
                receiver.shut_down();
            }
            *self.identity.lock() = None;
            *self.problem.lock() = None;
            tell_phones_changed(app);
        }
        Ok(())
    }

    async fn start(&self, app: &AppHandle) {
        let mut receiver = self.receiver.lock().await;
        if receiver.is_some() {
            return;
        }
        match self.open(app).await {
            Ok(opened) => {
                *self.problem.lock() = opened.discovery_problem().map(str::to_owned);
                log::info!("[nearby-share] ready to receive");
                *receiver = Some(opened);
                tell_phones_changed(app);
            }
            Err(problem) => {
                log::warn!("[nearby-share] did not start: {problem}");
                *self.problem.lock() = Some(problem);
            }
        }
    }

    async fn open(&self, app: &AppHandle) -> Result<Receiver, String> {
        let folder = receiving_folder(app)?;
        let stored = self.config.lock().certificate.clone();
        let (identity, new_certificate) =
            crate::blocking::run_blocking(move || ShareIdentity::load_or_create(stored.as_deref()))
                .await??;
        if let Some(certificate) = new_certificate {
            self.config.lock().certificate = Some(certificate);
            self.save(app)?;
        }
        let receiver = Receiver::start(
            &identity,
            ReceiverOptions {
                name: computer_name(),
                folder,
                ports: PORTS,
                discoverable: true,
                timing: Timing::default(),
            },
            Arc::new(AppDesk {
                app: app.clone(),
                config: self.config.clone(),
            }),
        )
        .await?;
        *self.identity.lock() = Some(Arc::new(identity));
        Ok(receiver)
    }

    /// Who this computer is to phones, while sharing is on.
    pub fn identity(&self) -> Option<Arc<ShareIdentity>> {
        self.identity.lock().clone()
    }

    /// What to tell a phone's helper over ADB, while sharing is on.
    pub async fn introduction(&self) -> Option<String> {
        let receiver = self.receiver.lock().await;
        receiver
            .as_ref()
            .map(|receiver| receiver.this_device().introduction())
    }

    /// Remembers a phone that was met over ADB. Phones already known that way change nothing.
    pub fn met_over_adb(&self, app: &AppHandle, met: MetPhone) -> Result<(), String> {
        {
            let mut config = self.config.lock();
            let before = config.phones.clone();
            config.met_over_adb(met, now_ms());
            if config.phones == before {
                return Ok(());
            }
        }
        tell_phones_changed(app);
        self.save(app)
    }

    /// The phones that let this computer send to them, and those that could after one step.
    pub fn phones(&self) -> Vec<KnownPhone> {
        let config = self.config.lock();
        config
            .phones
            .iter()
            .filter(|phone| phone.port.is_some() || phone.hardware.is_some())
            .cloned()
            .collect()
    }

    /// Notes that a phone answered just now. Kept with the next change, not written each time.
    pub fn seen(&self, fingerprint: &str) {
        self.config.lock().seen(fingerprint, now_ms());
    }

    /// Answers a waiting share and, when asked, trusts that phone from now on.
    pub async fn answer(
        &self,
        app: &AppHandle,
        id: &str,
        accept: bool,
        trust_as: Option<String>,
    ) -> Result<bool, String> {
        let receiver = self.receiver.lock().await;
        let Some(receiver) = receiver.as_ref() else {
            return Ok(false);
        };
        let fingerprint = receiver.waiting_fingerprint(id);
        let answered = receiver.answer(id, accept);
        if let (true, true, Some(name), Some(fingerprint)) =
            (answered, accept, trust_as, fingerprint)
        {
            self.config.lock().trust(TrustedPhone {
                fingerprint,
                name,
                trusted_at: now_ms(),
            });
            self.save(app)?;
        }
        Ok(answered)
    }

    pub async fn cancel(&self, id: &str) {
        if let Some(receiver) = self.receiver.lock().await.as_ref() {
            receiver.cancel(id);
        }
    }

    pub fn forget(&self, app: &AppHandle, fingerprint: &str) -> Result<(), String> {
        self.config.lock().forget(fingerprint);
        tell_phones_changed(app);
        self.save(app)
    }

    pub async fn status(&self, app: &AppHandle) -> Result<ShareStatus, String> {
        let port = self.receiver.lock().await.as_ref().map(Receiver::port);
        let config = self.config.lock().clone();
        Ok(ShareStatus {
            enabled: config.enabled,
            listening: port.is_some(),
            name: computer_name(),
            folder: receiving_folder(app)?.to_string_lossy().into_owned(),
            usual_port: port.is_none_or(|port| port == STANDARD_PORT),
            problem: self.problem.lock().clone(),
            trusted: config.trusted,
        })
    }

    fn save(&self, app: &AppHandle) -> Result<(), String> {
        save_config(app, &self.config)
    }
}

fn receiving_folder(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .download_dir()
        .map(|downloads| downloads.join(FOLDER_NAME))
        .map_err(|e| format!("The Downloads folder was not found: {e}"))
}

/// The name this computer has on the network, which phones show.
pub fn computer_name() -> String {
    sysinfo::System::host_name().unwrap_or_else(|| "This computer".into())
}
