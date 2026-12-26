//! What sharing remembers between runs (`nearby-share.json` in the app config folder). The
//! private key is not in it; see `identity`.

use std::io::Write;
use std::net::{IpAddr, Ipv4Addr};
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::phones::MetPhone;

/// Phones that shared here but were not heard of for the longest time make room for new ones.
const MAX_PHONES: usize = 20;
const CONFIG_FILE: &str = "nearby-share.json";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ShareConfig {
    pub enabled: bool,
    pub certificate: Option<String>,
    pub trusted: Vec<TrustedPhone>,
    pub phones: Vec<KnownPhone>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrustedPhone {
    pub fingerprint: String,
    pub name: String,
    pub trusted_at: u64,
}

/// A phone that proved who it is: with its certificate when a share was accepted here, or over
/// ADB.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KnownPhone {
    pub fingerprint: String,
    pub name: String,
    pub model: Option<String>,
    pub address: IpAddr,
    /// Where it listens, once its owner let this computer send there.
    pub port: Option<u16>,
    pub last_seen: u64,
    /// The handset's own serial, once this phone was met over ADB.
    #[serde(default)]
    pub hardware: Option<String>,
}

impl ShareConfig {
    /// Reads the config. A missing file is a first run; a damaged one starts over with sharing
    /// off, which is the safe side.
    pub fn load(dir: &Path) -> Self {
        let text = match std::fs::read_to_string(dir.join(CONFIG_FILE)) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(error) => {
                log::warn!("[nearby-share] could not read the settings: {error}");
                return Self::default();
            }
        };
        serde_json::from_str(&text).unwrap_or_else(|error| {
            log::warn!("[nearby-share] the settings are damaged, starting over: {error}");
            Self::default()
        })
    }

    pub fn save(&self, dir: &Path) -> Result<(), String> {
        let failed =
            |error: std::io::Error| format!("The sharing settings were not saved: {error}");
        let json = serde_json::to_vec_pretty(self)
            .map_err(|error| format!("The sharing settings were not saved: {error}"))?;
        std::fs::create_dir_all(dir).map_err(failed)?;
        let mut file = tempfile::NamedTempFile::new_in(dir).map_err(failed)?;
        file.write_all(&json).map_err(failed)?;
        file.as_file().sync_all().map_err(failed)?;
        file.persist(dir.join(CONFIG_FILE))
            .map_err(|refused| failed(refused.error))?;
        Ok(())
    }

    pub fn is_trusted(&self, fingerprint: &str) -> bool {
        self.trusted
            .iter()
            .any(|phone| phone.fingerprint.eq_ignore_ascii_case(fingerprint))
    }

    pub fn trust(&mut self, phone: TrustedPhone) {
        self.distrust(&phone.fingerprint);
        self.trusted.insert(0, phone);
    }

    fn distrust(&mut self, fingerprint: &str) {
        self.trusted
            .retain(|phone| !phone.fingerprint.eq_ignore_ascii_case(fingerprint));
    }

    pub fn forget(&mut self, fingerprint: &str) {
        self.distrust(fingerprint);
        self.phones
            .retain(|phone| !phone.fingerprint.eq_ignore_ascii_case(fingerprint));
    }

    pub fn phone(&self, fingerprint: &str) -> Option<&KnownPhone> {
        self.phones
            .iter()
            .find(|phone| phone.fingerprint.eq_ignore_ascii_case(fingerprint))
    }

    /// Remembers a phone after an accepted share. What it allowed earlier stays as it was.
    pub fn met(&mut self, phone: KnownPhone) {
        let known = self.phone(&phone.fingerprint);
        let port = known.and_then(|known| known.port).or(phone.port);
        let hardware = known.and_then(|known| known.hardware.clone());
        self.remember(KnownPhone {
            port,
            hardware,
            ..phone
        });
    }

    /// Remembers a phone whose helper answered over ADB. It tells its address by itself once it
    /// may be sent to. A helper that was installed anew is another one: the old one never returns.
    pub fn met_over_adb(&mut self, met: MetPhone, now: u64) {
        let gone: Vec<String> = self
            .phones
            .iter()
            .filter(|phone| {
                phone.hardware.as_ref() == Some(&met.hardware)
                    && !phone.fingerprint.eq_ignore_ascii_case(&met.fingerprint)
            })
            .map(|phone| phone.fingerprint.clone())
            .collect();
        for fingerprint in gone {
            self.forget(&fingerprint);
        }
        let known = self.phone(&met.fingerprint);
        let phone = KnownPhone {
            address: known.map_or(Ipv4Addr::UNSPECIFIED.into(), |known| known.address),
            port: known.and_then(|known| known.port).filter(|_| met.receives),
            last_seen: known.map_or(now, |known| known.last_seen),
            fingerprint: met.fingerprint,
            name: met.name,
            model: met.model,
            hardware: Some(met.hardware),
        };
        self.remember(phone);
    }

    fn remember(&mut self, phone: KnownPhone) {
        self.phones
            .retain(|known| !known.fingerprint.eq_ignore_ascii_case(&phone.fingerprint));
        self.phones.push(phone);
        self.phones
            .sort_by_key(|known| std::cmp::Reverse(known.last_seen));
        self.phones.truncate(MAX_PHONES);
    }

    /// Notes where a phone listens now, or that it no longer does. `false` for a phone that is
    /// not known yet: nobody gets on the list by themselves.
    pub fn introduced(&mut self, phone: KnownPhone) -> bool {
        let known = self
            .phones
            .iter_mut()
            .find(|known| known.fingerprint.eq_ignore_ascii_case(&phone.fingerprint));
        match known {
            Some(known) => {
                let hardware = known.hardware.take();
                *known = KnownPhone { hardware, ..phone };
                true
            }
            None => false,
        }
    }

    pub fn seen(&mut self, fingerprint: &str, now: u64) {
        for phone in &mut self.phones {
            if phone.fingerprint.eq_ignore_ascii_case(fingerprint) {
                phone.last_seen = now;
            }
        }
    }
}
