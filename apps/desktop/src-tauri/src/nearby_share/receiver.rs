//! The running receiver: a listening port, the shares in progress and a way to stop both.

use std::net::{Ipv4Addr, SocketAddr};
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;
use tokio_util::sync::CancellationToken;

use super::conclude;
use super::desk::{CloseReason, ShareDesk};
use super::discovery::Discovery;
use super::identity::ShareIdentity;
use super::listener::{Peer, TlsListener};
use super::registry::{Answer, Registry};
use super::routes::{router, stop_transfer, Reception, Timing};
use super::tls;
use super::wire::{DeviceInfo, STANDARD_PORT};

/// The standard port first, then its neighbours for when another app already uses it.
pub const PORTS: RangeInclusive<u16> = STANDARD_PORT..=STANDARD_PORT + 9;

pub struct ReceiverOptions {
    pub name: String,
    pub folder: PathBuf,
    pub ports: RangeInclusive<u16>,
    pub discoverable: bool,
    pub timing: Timing,
}

pub struct Receiver {
    reception: Arc<Reception>,
    stop: CancellationToken,
    port: u16,
    discovery_problem: Option<String>,
}

impl Receiver {
    pub async fn start(
        identity: &ShareIdentity,
        options: ReceiverOptions,
        desk: Arc<dyn ShareDesk>,
    ) -> Result<Self, String> {
        let acceptor = TlsAcceptor::from(Arc::new(tls::server_config(identity)?));
        let tcp = bind_first(options.ports).await?;
        let port = tcp
            .local_addr()
            .map_err(|e| format!("The receiving port is unknown: {e}"))?
            .port();
        let this_device = DeviceInfo {
            port,
            ..DeviceInfo::computer(options.name, identity.fingerprint())
        };
        let stop = CancellationToken::new();
        let listener = TlsListener::start(tcp, acceptor, stop.clone())
            .map_err(|e| format!("The receiving port could not be opened: {e}"))?;
        let reception = Arc::new(Reception {
            this_device: this_device.clone(),
            folder: options.folder,
            desk,
            registry: Registry::default(),
            timing: options.timing,
        });
        let service = router(reception.clone()).into_make_service_with_connect_info::<Peer>();
        let stopping = stop.clone();
        tokio::spawn(async move {
            tokio::select! {
                () = stopping.cancelled() => {}
                served = axum::serve(listener, service) => {
                    if let Err(error) = served {
                        log::error!("[nearby-share] the receiver stopped: {error}");
                    }
                }
            }
        });
        let discovery_problem = if options.discoverable {
            match Discovery::bind(this_device) {
                Ok(discovery) => {
                    tokio::spawn(discovery.run(stop.clone()));
                    None
                }
                Err(problem) => {
                    log::warn!("[nearby-share] {problem}");
                    Some(problem)
                }
            }
        } else {
            None
        };
        Ok(Self {
            reception,
            stop,
            port,
            discovery_problem,
        })
    }

    pub fn this_device(&self) -> &DeviceInfo {
        &self.reception.this_device
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn discovery_problem(&self) -> Option<&str> {
        self.discovery_problem.as_deref()
    }

    pub fn answer(&self, id: &str, accept: bool) -> bool {
        let answer = if accept {
            Answer::Accept
        } else {
            Answer::Decline
        };
        self.reception.registry.answer(id, answer)
    }

    /// Stops one share, whether it waits for an answer or its files are arriving.
    pub fn cancel(&self, id: &str) {
        if !self.reception.registry.answer(id, Answer::CancelledHere) {
            stop_transfer(&self.reception, id, CloseReason::CancelledHere);
        }
    }

    /// The proven identity behind a share that waits for an answer.
    pub fn waiting_fingerprint(&self, id: &str) -> Option<String> {
        self.reception.registry.waiting_fingerprint(id)
    }
}

impl Receiver {
    /// Stops receiving; what already arrived is kept and reported.
    pub fn shut_down(self) {
        self.stop.cancel();
        for transfer in self.reception.registry.drain() {
            transfer.stop.cancel();
            tokio::spawn(conclude::files(
                self.reception.desk.clone(),
                transfer,
                CloseReason::CancelledHere,
            ));
        }
    }
}

impl Drop for Receiver {
    fn drop(&mut self) {
        self.stop.cancel();
        for transfer in self.reception.registry.drain() {
            transfer.stop.cancel();
        }
    }
}

async fn bind_first(ports: RangeInclusive<u16>) -> Result<TcpListener, String> {
    let mut problem = String::from("no port was given");
    for port in ports {
        match TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, port))).await {
            Ok(listener) => return Ok(listener),
            Err(error) => problem = error.to_string(),
        }
    }
    Err(format!("No port is free to receive on: {problem}"))
}
