//! Which phones could be sent to right now.

use std::sync::Arc;
use std::time::Duration;

use futures_util::future::join_all;
use serde::Serialize;

use super::link::PhoneLink;
use crate::nearby_share::{KnownPhone, NearbyShare, ShareIdentity};

/// Long enough for a phone on a busy Wi-Fi, short enough to be told apart from a sleeping one.
pub const PATIENCE: Duration = Duration::from_millis(2_500);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PhoneView {
    pub fingerprint: String,
    pub name: String,
    pub model: Option<String>,
    pub last_seen: u64,
    /// `None` while nobody has checked.
    pub reachable: Option<bool>,
    /// Its owner has not let this computer send there yet.
    pub needs_allow: bool,
    /// The handset's own serial, when it was met over ADB.
    pub hardware: Option<String>,
}

impl PhoneView {
    fn of(phone: KnownPhone, reachable: Option<bool>) -> Self {
        Self {
            needs_allow: phone.port.is_none(),
            hardware: phone.hardware,
            fingerprint: phone.fingerprint,
            name: phone.name,
            model: phone.model,
            last_seen: phone.last_seen,
            reachable,
        }
    }
}

pub async fn is_there(identity: &ShareIdentity, phone: &KnownPhone) -> bool {
    match PhoneLink::open(identity, phone, PATIENCE).await {
        Ok(mut link) => link.check(PATIENCE).await.is_ok(),
        Err(_) => false,
    }
}

/// The phones that allow sending there or could, those that do checked when `look` is set.
pub async fn phones(share: &NearbyShare, look: bool) -> Vec<PhoneView> {
    let Some(identity) = share.identity() else {
        return Vec::new();
    };
    let known = share.phones();
    if !look {
        return known
            .into_iter()
            .map(|phone| PhoneView::of(phone, None))
            .collect();
    }
    let checks = known.into_iter().map(|phone| {
        let identity: Arc<ShareIdentity> = identity.clone();
        async move {
            if phone.port.is_none() {
                return PhoneView::of(phone, None);
            }
            let there = is_there(&identity, &phone).await;
            if there {
                share.seen(&phone.fingerprint);
            }
            PhoneView::of(phone, Some(there))
        }
    });
    join_all(checks).await
}
