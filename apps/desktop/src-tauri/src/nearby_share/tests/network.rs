use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use tokio::net::UdpSocket;
use tokio_util::sync::CancellationToken;

use crate::nearby_share::discovery::{asks_for_devices, Discovery};
use crate::nearby_share::listener::is_local;
use crate::nearby_share::wire::DeviceInfo;

fn device(fingerprint: &str, announce: Option<bool>) -> DeviceInfo {
    DeviceInfo {
        alias: "Device".into(),
        version: "2.2".into(),
        device_model: None,
        device_type: None,
        fingerprint: fingerprint.into(),
        port: 53317,
        protocol: "https".into(),
        download: false,
        announce,
        receives: None,
    }
}

#[tokio::test]
async fn a_phone_that_asks_is_answered_where_it_asked_from() {
    let discovery = Discovery::bind_to(device("COMPUTER", None), 0).expect("discovery");
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, discovery.port()));
    let stop = CancellationToken::new();
    tokio::spawn(discovery.run(stop.clone()));

    let phone = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("phone");
    let question = serde_json::to_vec(&device("PHONE", Some(true))).expect("question");
    phone.send_to(&question, address).await.expect("ask");
    let mut buffer = [0_u8; 2048];
    let (length, _) = tokio::time::timeout(Duration::from_secs(5), phone.recv_from(&mut buffer))
        .await
        .expect("an answer in time")
        .expect("an answer");
    let answer: DeviceInfo = serde_json::from_slice(&buffer[..length]).expect("device");
    assert_eq!(answer.fingerprint, "COMPUTER");
    assert_eq!(answer.announce, Some(false));
    stop.cancel();
}

#[test]
fn only_questions_from_others_are_answered() {
    let datagram = |fingerprint: &str, announce| {
        serde_json::to_vec(&device(fingerprint, announce)).expect("datagram")
    };
    assert!(asks_for_devices(&datagram("OTHER", Some(true)), "ME"));
    assert!(!asks_for_devices(&datagram("me", Some(true)), "ME"));
    assert!(!asks_for_devices(&datagram("OTHER", Some(false)), "ME"));
    assert!(!asks_for_devices(&datagram("OTHER", None), "ME"));
    assert!(!asks_for_devices(b"not json", "ME"));
}

#[test]
fn only_local_networks_may_connect() {
    for local in [
        "192.168.1.4",
        "10.0.2.2",
        "172.16.0.9",
        "127.0.0.1",
        "fe80::1",
    ] {
        assert!(is_local(local.parse().expect("address")), "{local}");
    }
    for remote in ["8.8.8.8", "172.32.0.1", "2001:4860:4860::8888"] {
        assert!(!is_local(remote.parse().expect("address")), "{remote}");
    }
}
