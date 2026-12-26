//! Lets phones find this computer: it announces itself on the local network and answers
//! phones that ask. Everything here is sent in the clear, so nothing private is in it, and
//! nothing heard here is trusted: the encrypted connection proves who is who.

use std::collections::HashSet;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;

use socket2::{Domain, Protocol, SockRef, Socket, Type};
use tokio::net::UdpSocket;
use tokio_util::sync::CancellationToken;

use super::listener::is_local;
use super::wire::{DeviceInfo, STANDARD_PORT};

const GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 167);
const NETWORK_CHECK: Duration = Duration::from_secs(20);
const RECEIVE_RETRY: Duration = Duration::from_millis(500);
const MAX_DATAGRAM_BYTES: usize = 16 * 1024;

pub struct Discovery {
    socket: UdpSocket,
    port: u16,
    this_device: DeviceInfo,
    joined: HashSet<Ipv4Addr>,
}

impl Discovery {
    pub fn bind(this_device: DeviceInfo) -> Result<Self, String> {
        Self::bind_to(this_device, STANDARD_PORT)
    }

    pub fn bind_to(this_device: DeviceInfo, port: u16) -> Result<Self, String> {
        let socket = shared_socket(port)
            .map_err(|e| format!("Phones cannot look for this computer: {e}"))?;
        let port = socket.local_addr().map_or(port, |address| address.port());
        Ok(Self {
            socket,
            port,
            this_device,
            joined: HashSet::new(),
        })
    }

    #[cfg(test)]
    pub fn port(&self) -> u16 {
        self.port
    }

    pub async fn run(mut self, stop: CancellationToken) {
        let mut network_check = tokio::time::interval(NETWORK_CHECK);
        let mut buffer = vec![0_u8; MAX_DATAGRAM_BYTES];
        loop {
            tokio::select! {
                () = stop.cancelled() => return,
                _ = network_check.tick() => {
                    if self.join_networks() {
                        self.announce().await;
                    }
                }
                received = self.socket.recv_from(&mut buffer) => match received {
                    Ok((length, from)) => self.answer(&buffer[..length], from).await,
                    Err(error) => {
                        log::debug!("[nearby-share] discovery could not read: {error}");
                        tokio::time::sleep(RECEIVE_RETRY).await;
                    }
                },
            }
        }
    }

    /// Joins networks that appeared, such as another Wi-Fi. `true` when there was a new one.
    fn join_networks(&mut self) -> bool {
        let current = local_networks();
        self.joined.retain(|address| current.contains(address));
        let mut found = false;
        for address in current {
            if self.joined.contains(&address) {
                continue;
            }
            match self.socket.join_multicast_v4(GROUP, address) {
                Ok(()) => {
                    self.joined.insert(address);
                    found = true;
                }
                Err(error) if error.kind() == io::ErrorKind::AddrInUse => {
                    self.joined.insert(address);
                }
                Err(error) => log::debug!("[nearby-share] a network was not joined: {error}"),
            }
        }
        found
    }

    async fn announce(&self) {
        let message = self.message(true);
        for address in &self.joined {
            if let Err(error) = SockRef::from(&self.socket).set_multicast_if_v4(address) {
                log::debug!("[nearby-share] a network cannot be used: {error}");
                continue;
            }
            self.send(&message, SocketAddrV4::new(GROUP, self.port).into())
                .await;
        }
    }

    /// Answers a phone at the address it asked from, so it needs no multicast of its own.
    async fn answer(&self, datagram: &[u8], from: SocketAddr) {
        if !asks_for_devices(datagram, &self.this_device.fingerprint) || !is_local(from.ip()) {
            return;
        }
        self.send(&self.message(false), from).await;
    }

    async fn send(&self, message: &[u8], to: SocketAddr) {
        if let Err(error) = self.socket.send_to(message, to).await {
            log::debug!("[nearby-share] discovery could not write: {error}");
        }
    }

    fn message(&self, announce: bool) -> Vec<u8> {
        serde_json::to_vec(&DeviceInfo {
            announce: Some(announce),
            ..self.this_device.clone()
        })
        .unwrap_or_default()
    }
}

/// Whether a datagram is another device asking who is there. Answers are never answered, so
/// two computers cannot keep each other talking.
pub fn asks_for_devices(datagram: &[u8], own_fingerprint: &str) -> bool {
    serde_json::from_slice::<DeviceInfo>(datagram).is_ok_and(|device| {
        device.announce == Some(true) && !device.fingerprint.eq_ignore_ascii_case(own_fingerprint)
    })
}

fn shared_socket(port: u16) -> io::Result<UdpSocket> {
    let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    socket.set_reuse_address(true)?;
    socket.set_nonblocking(true)?;
    socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, port).into())?;
    UdpSocket::from_std(socket.into())
}

pub fn local_networks() -> HashSet<Ipv4Addr> {
    match if_addrs::get_if_addrs() {
        Ok(interfaces) => interfaces
            .into_iter()
            .filter_map(|interface| match interface.ip() {
                IpAddr::V4(ip) if ip.is_private() || ip.is_link_local() => Some(ip),
                _ => None,
            })
            .collect(),
        Err(error) => {
            log::warn!("[nearby-share] could not list networks: {error}");
            HashSet::new()
        }
    }
}
