//! One encrypted connection to one phone. A whole send uses a single connection, which spares
//! the phone a handshake per file, and hanging up is how a send is broken off.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyExt, Full};
use hyper::body::Bytes;
use hyper::client::conn::http1::{self, SendRequest};
use hyper::header::{CONTENT_LENGTH, CONTENT_TYPE, HOST};
use hyper::{Method, Request, StatusCode};
use hyper_util::rt::TokioIo;
use rustls::pki_types::ServerName;
use tokio::net::TcpStream;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;

use super::trouble::Trouble;
use crate::nearby_share::{
    client_config, KnownPhone, PrepareRequest, PrepareResponse, ShareIdentity, INFO_PATH,
    PREPARE_PATH, UPLOAD_PATH,
};

const ANSWER_WITHIN: Duration = Duration::from_secs(20);

pub type PhoneBody = UnsyncBoxBody<Bytes, io::Error>;

pub struct PhoneLink {
    requests: SendRequest<PhoneBody>,
    connection: JoinHandle<()>,
}

impl Drop for PhoneLink {
    fn drop(&mut self) {
        self.connection.abort();
    }
}

impl PhoneLink {
    /// Connects to `phone` where it was last seen, and to nobody else who may be there now.
    pub async fn open(
        identity: &ShareIdentity,
        phone: &KnownPhone,
        patience: Duration,
    ) -> Result<Self, Trouble> {
        let port = phone.port.ok_or(Trouble::NotAllowed)?;
        let config = client_config(Some(identity), &phone.fingerprint).map_err(Trouble::Other)?;
        let address = SocketAddr::new(phone.address, port);
        let connecting = async {
            let tcp = TcpStream::connect(address).await?;
            tcp.set_nodelay(true)?;
            TlsConnector::from(Arc::new(config))
                .connect(ServerName::IpAddress(phone.address.into()), tcp)
                .await
        };
        let stream = timeout(patience, connecting)
            .await
            .map_err(|_| Trouble::Asleep)?
            .map_err(|error| {
                log::debug!("[nearby-send] the phone did not answer: {error}");
                Trouble::Asleep
            })?;
        let (requests, connection) = http1::handshake(TokioIo::new(stream)).await.map_err(lost)?;
        let connection = tokio::spawn(async move {
            if let Err(error) = connection.await {
                log::debug!("[nearby-send] the connection ended: {error}");
            }
        });
        Ok(Self {
            requests,
            connection,
        })
    }

    /// Whether the phone is there and still lets this computer in.
    pub async fn check(&mut self, patience: Duration) -> Result<(), Trouble> {
        let nothing = Full::default().map_err(io::Error::other).boxed_unsync();
        let answer = timeout(patience, self.request(Method::GET, INFO_PATH, 0, nothing))
            .await
            .map_err(|_| Trouble::Asleep)??;
        match answer.0 {
            StatusCode::OK => Ok(()),
            other => Err(unexpected(other)),
        }
    }

    /// Offers files or a text. A text has arrived when this returns, and needs no upload.
    pub async fn offer(
        &mut self,
        request: &PrepareRequest,
    ) -> Result<Option<PrepareResponse>, Trouble> {
        let body = serde_json::to_vec(request).map_err(|e| Trouble::Other(e.to_string()))?;
        let length = body.len() as u64;
        let body = Full::from(body).map_err(io::Error::other).boxed_unsync();
        let offering = self.request(Method::POST, PREPARE_PATH, length, body);
        let (status, answer) = timeout(ANSWER_WITHIN, offering)
            .await
            .map_err(|_| Trouble::Lost)??;
        match status {
            StatusCode::OK => serde_json::from_slice(&answer)
                .map(Some)
                .map_err(|_| unexpected(status)),
            StatusCode::NO_CONTENT => Ok(None),
            StatusCode::CONFLICT => Err(Trouble::Busy),
            StatusCode::INSUFFICIENT_STORAGE => Err(Trouble::Full),
            StatusCode::FORBIDDEN => Err(Trouble::NotAllowed),
            other => Err(unexpected(other)),
        }
    }

    /// Sends one accepted file. `false` when the phone could not keep it.
    pub async fn upload(
        &mut self,
        accepted: &PrepareResponse,
        id: &str,
        length: u64,
        content: PhoneBody,
    ) -> Result<bool, Trouble> {
        let session = &accepted.session_id;
        let Some(token) = accepted.files.get(id) else {
            return Ok(false);
        };
        let path = format!("{UPLOAD_PATH}?sessionId={session}&fileId={id}&token={token}");
        let (status, _) = self.request(Method::POST, &path, length, content).await?;
        match status {
            StatusCode::OK => Ok(true),
            StatusCode::BAD_REQUEST | StatusCode::INTERNAL_SERVER_ERROR => Ok(false),
            other => Err(unexpected(other)),
        }
    }

    async fn request(
        &mut self,
        method: Method,
        path: &str,
        length: u64,
        body: PhoneBody,
    ) -> Result<(StatusCode, Bytes), Trouble> {
        let request = Request::builder()
            .method(method)
            .uri(path)
            .header(HOST, "phone")
            .header(CONTENT_TYPE, "application/json")
            .header(CONTENT_LENGTH, length)
            .body(body)
            .map_err(|e| Trouble::Other(format!("The phone's answer made no sense: {e}")))?;
        self.requests.ready().await.map_err(lost)?;
        let response = self.requests.send_request(request).await.map_err(lost)?;
        let status = response.status();
        let body = response.into_body().collect().await.map_err(lost)?;
        Ok((status, body.to_bytes()))
    }
}

fn lost(error: hyper::Error) -> Trouble {
    log::debug!("[nearby-send] the phone was lost: {error}");
    Trouble::Lost
}

fn unexpected(status: StatusCode) -> Trouble {
    Trouble::Other(format!("The phone answered with {status}"))
}
