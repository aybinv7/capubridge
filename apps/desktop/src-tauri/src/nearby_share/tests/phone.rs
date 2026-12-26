//! A simulated phone: it speaks to the receiver over the network the way the helper app does,
//! with its own certificate and with the computer's fingerprint pinned.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use rustls::pki_types::ServerName;
use rustls::ClientConfig;
use tokio::net::TcpStream;
use tokio_rustls::client::TlsStream;
use tokio_rustls::TlsConnector;

use crate::nearby_share::identity::ShareIdentity;
use crate::nearby_share::pinned::client_config;
use crate::nearby_share::wire::{
    DeviceInfo, OfferedFile, PrepareRequest, PrepareResponse, CANCEL_PATH, PREPARE_PATH,
    REGISTER_PATH, UPLOAD_PATH,
};

pub struct Phone {
    pub identity: ShareIdentity,
    config: Arc<ClientConfig>,
    port: u16,
}

impl Phone {
    pub fn new(port: u16, computer_fingerprint: &str) -> Self {
        Self::build(port, computer_fingerprint, true)
    }

    pub fn anonymous(port: u16, computer_fingerprint: &str) -> Self {
        Self::build(port, computer_fingerprint, false)
    }

    fn build(port: u16, computer_fingerprint: &str, with_certificate: bool) -> Self {
        let identity = ShareIdentity::generate().expect("phone identity");
        let shown = with_certificate.then_some(&identity);
        let config = client_config(shown, computer_fingerprint).expect("client side");
        Self {
            identity,
            config: Arc::new(config),
            port,
        }
    }

    pub async fn connect(&self) -> std::io::Result<TlsStream<TcpStream>> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let tcp = TcpStream::connect(address).await?;
        TlsConnector::from(self.config.clone())
            .connect(ServerName::IpAddress(address.ip().into()), tcp)
            .await
    }

    pub async fn post(&self, path: &str, body: impl Into<Bytes>) -> (StatusCode, Bytes) {
        let stream = self.connect().await.expect("connect");
        let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
            .await
            .expect("handshake");
        let connection = tokio::spawn(connection);
        let request = Request::post(path)
            .header("host", "computer")
            .header("content-type", "application/json")
            .body(Full::new(body.into()))
            .expect("request");
        let response = sender.send_request(request).await.expect("response");
        let status = response.status();
        let body = response
            .into_body()
            .collect()
            .await
            .expect("body")
            .to_bytes();
        connection.abort();
        (status, body)
    }

    pub fn offer(&self, files: &[(&str, &str, &[u8])]) -> PrepareRequest {
        let files = files
            .iter()
            .enumerate()
            .map(|(index, (name, mime, bytes))| {
                let id = format!("f{index}");
                let file = OfferedFile {
                    id: id.clone(),
                    file_name: (*name).into(),
                    size: bytes.len() as u64,
                    file_type: (*mime).into(),
                    sha256: None,
                    preview: None,
                };
                (id, file)
            })
            .collect();
        self.request(files)
    }

    pub fn message(&self, text: &str) -> PrepareRequest {
        let file = OfferedFile {
            id: "f0".into(),
            file_name: "text.txt".into(),
            size: text.len() as u64,
            file_type: "text/plain".into(),
            sha256: None,
            preview: Some(text.into()),
        };
        self.request(HashMap::from([("f0".into(), file)]))
    }

    fn request(&self, files: HashMap<String, OfferedFile>) -> PrepareRequest {
        PrepareRequest {
            info: DeviceInfo {
                alias: "Test phone".into(),
                version: "2.2".into(),
                device_model: Some("Pixel".into()),
                device_type: Some("mobile".into()),
                fingerprint: self.identity.fingerprint().into(),
                port: 53317,
                protocol: "https".into(),
                download: false,
                announce: None,
                receives: None,
            },
            files,
        }
    }

    pub async fn prepare(&self, request: &PrepareRequest) -> (StatusCode, Option<PrepareResponse>) {
        let (status, body) = self
            .post(PREPARE_PATH, serde_json::to_vec(request).expect("offer"))
            .await;
        (status, serde_json::from_slice(&body).ok())
    }

    pub async fn upload(&self, accepted: &PrepareResponse, id: &str, bytes: &[u8]) -> StatusCode {
        self.upload_with(&accepted.session_id, id, &accepted.files[id], bytes)
            .await
    }

    pub async fn upload_with(
        &self,
        session: &str,
        id: &str,
        token: &str,
        bytes: &[u8],
    ) -> StatusCode {
        let path = format!("{UPLOAD_PATH}?sessionId={session}&fileId={id}&token={token}");
        self.post(&path, bytes.to_vec()).await.0
    }

    pub async fn cancel(&self, session: Option<&str>) -> StatusCode {
        let query = session
            .map(|id| format!("?sessionId={id}"))
            .unwrap_or_default();
        self.post(&format!("{CANCEL_PATH}{query}"), Bytes::new())
            .await
            .0
    }

    /// Says that this computer may send here at `port`, or no longer when there is none.
    pub async fn introduce(&self, port: Option<u16>) -> StatusCode {
        let mut info = self.request(HashMap::new()).info;
        info.receives = Some(port.is_some());
        info.port = port.unwrap_or(info.port);
        self.post(
            REGISTER_PATH,
            serde_json::to_vec(&info).expect("introduction"),
        )
        .await
        .0
    }
}
