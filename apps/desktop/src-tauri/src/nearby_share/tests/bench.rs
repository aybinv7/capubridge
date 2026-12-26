//! A receiver on a free port with a clipboard and trusted phones that live in memory, so no
//! test touches the real clipboard, the real Downloads folder or the credential store.

use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;
use tokio::sync::mpsc;

use super::phone::Phone;
use crate::nearby_share::config::{KnownPhone, ShareConfig};
use crate::nearby_share::desk::{ClipboardContent, ShareDesk, ShareEvent};
use crate::nearby_share::identity::ShareIdentity;
use crate::nearby_share::listener::Peer;
use crate::nearby_share::phones::known_phone;
use crate::nearby_share::receiver::{Receiver, ReceiverOptions};
use crate::nearby_share::routes::Timing;
use crate::nearby_share::wire::DeviceInfo;

const EVENT_WAIT: Duration = Duration::from_secs(10);

struct MemoryDesk {
    events: mpsc::UnboundedSender<ShareEvent>,
    clipboard: Mutex<Vec<ClipboardContent>>,
    trusted: Mutex<Vec<String>>,
    config: Mutex<ShareConfig>,
}

impl ShareDesk for MemoryDesk {
    fn emit(&self, event: ShareEvent) {
        let _ = self.events.send(event);
    }

    fn copy(&self, content: ClipboardContent) -> Result<(), String> {
        self.clipboard.lock().push(content);
        Ok(())
    }

    fn is_trusted(&self, fingerprint: &str) -> bool {
        self.trusted.lock().iter().any(|known| known == fingerprint)
    }

    fn met(&self, peer: &Peer, info: &DeviceInfo) {
        if let Some(phone) = known_phone(peer, info) {
            self.config.lock().met(phone);
        }
    }

    fn introduced(&self, peer: &Peer, info: &DeviceInfo) -> bool {
        known_phone(peer, info).is_some_and(|phone| self.config.lock().introduced(phone))
    }
}

pub struct Bench {
    pub receiver: Receiver,
    pub folder: tempfile::TempDir,
    pub identity: ShareIdentity,
    desk: Arc<MemoryDesk>,
    events: mpsc::UnboundedReceiver<ShareEvent>,
    /// How long to wait for the next event.
    pub wait: Duration,
}

impl Bench {
    pub async fn start() -> Self {
        Self::with_timing(Timing::default()).await
    }

    pub async fn with_timing(timing: Timing) -> Self {
        let (sender, events) = mpsc::unbounded_channel();
        let desk = Arc::new(MemoryDesk {
            events: sender,
            clipboard: Mutex::default(),
            trusted: Mutex::default(),
            config: Mutex::default(),
        });
        let folder = tempfile::tempdir().expect("folder");
        let identity = ShareIdentity::generate().expect("identity");
        let receiver = Receiver::start(
            &identity,
            ReceiverOptions {
                name: "Test computer".into(),
                folder: folder.path().to_path_buf(),
                ports: 0..=0,
                discoverable: false,
                timing,
            },
            desk.clone(),
        )
        .await
        .expect("receiver");
        Self {
            receiver,
            folder,
            identity,
            desk,
            events,
            wait: EVENT_WAIT,
        }
    }

    pub fn phone(&self) -> Phone {
        Phone::new(self.receiver.port(), self.identity.fingerprint())
    }

    pub fn trusted_phone(&self) -> Phone {
        let phone = self.phone();
        self.desk
            .trusted
            .lock()
            .push(phone.identity.fingerprint().into());
        phone
    }

    /// The next event that is not a progress report.
    pub async fn event(&mut self) -> ShareEvent {
        loop {
            let event = tokio::time::timeout(self.wait, self.events.recv())
                .await
                .expect("an event in time")
                .expect("an open channel");
            if !matches!(event, ShareEvent::Progress { .. }) {
                return event;
            }
        }
    }

    pub async fn offered(&mut self) -> (String, bool) {
        match self.event().await {
            ShareEvent::Offered {
                id, needs_answer, ..
            } => (id, needs_answer),
            other => panic!("expected an offer, got {other:?}"),
        }
    }

    pub fn phones(&self) -> Vec<KnownPhone> {
        self.desk.config.lock().phones.clone()
    }

    pub fn copied(&self) -> Vec<ClipboardContent> {
        std::mem::take(&mut *self.desk.clipboard.lock())
    }

    pub fn file_names(&self) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(self.folder.path())
            .expect("folder")
            .map(|entry| {
                entry
                    .expect("entry")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        names.sort();
        names
    }
}
