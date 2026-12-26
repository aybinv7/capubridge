//! This computer's identity on the local network: a self-signed certificate whose SHA-256 is
//! the fingerprint phones remember it by. The private key stays in the system credential store.

use base64::{engine::general_purpose::STANDARD, Engine};
use keyring::Entry;
use rcgen::{date_time_ymd, CertificateParams, DistinguishedName, DnType, KeyPair};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use sha2::{Digest, Sha256};

const CREDENTIAL_SERVICE: &str = "capubridge.desktop.nearby-share";
const CREDENTIAL_NAME: &str = "identity";

pub struct ShareIdentity {
    certificate: CertificateDer<'static>,
    key: Vec<u8>,
    fingerprint: String,
}

impl ShareIdentity {
    pub fn generate() -> Result<Self, String> {
        let key = KeyPair::generate().map_err(|e| format!("Could not create a key: {e}"))?;
        let mut params = CertificateParams::default();
        params.distinguished_name = DistinguishedName::new();
        params
            .distinguished_name
            .push(DnType::CommonName, "Capubridge");
        params.not_before = date_time_ymd(2025, 1, 1);
        params.not_after = date_time_ymd(2049, 1, 1);
        let certificate = params
            .self_signed(&key)
            .map_err(|e| format!("Could not create a certificate: {e}"))?;
        Ok(Self::from_parts(
            certificate.der().clone(),
            key.serialize_der(),
        ))
    }

    fn from_parts(certificate: CertificateDer<'static>, key: Vec<u8>) -> Self {
        Self {
            fingerprint: fingerprint_of(&certificate),
            certificate,
            key,
        }
    }

    /// Loads the identity whose public half is `stored_certificate`, or creates a new one when
    /// either half is missing. The second value is the certificate to store when it is new.
    pub fn load_or_create(
        stored_certificate: Option<&str>,
    ) -> Result<(Self, Option<String>), String> {
        let entry = Entry::new(CREDENTIAL_SERVICE, CREDENTIAL_NAME)
            .map_err(|e| format!("The credential store is unavailable: {e}"))?;
        if let Some(certificate) = stored_certificate.and_then(|text| STANDARD.decode(text).ok()) {
            match entry.get_password() {
                Ok(key) => {
                    if let Ok(key) = STANDARD.decode(key) {
                        let identity = Self::from_parts(CertificateDer::from(certificate), key);
                        if super::tls::server_config(&identity).is_ok() {
                            return Ok((identity, None));
                        }
                    }
                }
                Err(keyring::Error::NoEntry) => {}
                Err(error) => return Err(format!("The credential store did not answer: {error}")),
            }
        }
        let identity = Self::generate()?;
        entry
            .set_password(&STANDARD.encode(&identity.key))
            .map_err(|e| format!("The key could not be kept in the credential store: {e}"))?;
        let certificate = STANDARD.encode(&identity.certificate);
        Ok((identity, Some(certificate)))
    }

    pub fn fingerprint(&self) -> &str {
        &self.fingerprint
    }

    pub fn certificate(&self) -> CertificateDer<'static> {
        self.certificate.clone()
    }

    pub fn private_key(&self) -> PrivateKeyDer<'static> {
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.key.clone()))
    }
}

/// The SHA-256 of a DER certificate in uppercase hex, the form LocalSend uses.
pub fn fingerprint_of(certificate: &[u8]) -> String {
    hex_upper(&Sha256::digest(certificate))
}

pub fn hex_upper(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02X}")).collect()
}
