//! A phone's helper in memory: it speaks over the network the way the Android one does, and only
//! lets the computer in that it was told about.

use std::collections::BTreeMap;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use hyper_util::rt::TokioIo;
use hyper_util::service::TowerToHyperService;
use parking_lot::Mutex;
use tokio::net::TcpListener;
use tokio_rustls::TlsAcceptor;

use crate::nearby_share::{
    server_config, KnownPhone, PrepareRequest, PrepareResponse, ShareIdentity, UploadQuery,
    INFO_PATH, PREPARE_PATH, UPLOAD_PATH,
};

#[derive(Default)]
pub struct Inbox {
    pub files: Mutex<BTreeMap<String, Vec<u8>>>,
    pub texts: Mutex<Vec<String>>,
    /// Answers every offer with this instead.
    pub refuses: Mutex<Option<StatusCode>>,
    /// Never answers an upload.
    pub freezes: Mutex<bool>,
    offered: Mutex<BTreeMap<String, String>>,
}

pub struct Helper {
    pub inbox: Arc<Inbox>,
    pub phone: KnownPhone,
}

impl Helper {
    pub async fn start() -> Self {
        let identity = ShareIdentity::generate().expect("identity");
        let acceptor = TlsAcceptor::from(Arc::new(server_config(&identity).expect("server")));
        let tcp = TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, 0)))
            .await
            .expect("a port");
        let port = tcp.local_addr().expect("address").port();
        let inbox = Arc::new(Inbox::default());
        let router = Router::new()
            .route(INFO_PATH, get(|| async { StatusCode::OK }))
            .route(PREPARE_PATH, post(prepare))
            .route(UPLOAD_PATH, post(upload))
            .layer(DefaultBodyLimit::disable())
            .with_state(inbox.clone());
        tokio::spawn(async move {
            while let Ok((stream, _)) = tcp.accept().await {
                let acceptor = acceptor.clone();
                let service = TowerToHyperService::new(router.clone());
                tokio::spawn(async move {
                    if let Ok(stream) = acceptor.accept(stream).await {
                        let _ = hyper::server::conn::http1::Builder::new()
                            .serve_connection(TokioIo::new(stream), service)
                            .await;
                    }
                });
            }
        });
        let phone = KnownPhone {
            fingerprint: identity.fingerprint().into(),
            name: "Test phone".into(),
            model: None,
            address: Ipv4Addr::LOCALHOST.into(),
            port: Some(port),
            last_seen: 0,
            hardware: None,
        };
        Self { inbox, phone }
    }
}

async fn prepare(State(inbox): State<Arc<Inbox>>, Json(request): Json<PrepareRequest>) -> Response {
    if let Some(status) = *inbox.refuses.lock() {
        return status.into_response();
    }
    if let Some(text) = request.message() {
        inbox.texts.lock().push(text.into());
        return StatusCode::NO_CONTENT.into_response();
    }
    let tokens = request
        .files
        .values()
        .map(|file| (file.id.clone(), format!("token-{}", file.id)))
        .collect();
    *inbox.offered.lock() = request
        .files
        .into_values()
        .map(|file| (file.id, file.file_name))
        .collect();
    Json(PrepareResponse {
        session_id: "session".into(),
        files: tokens,
    })
    .into_response()
}

async fn upload(
    State(inbox): State<Arc<Inbox>>,
    Query(query): Query<UploadQuery>,
    body: Bytes,
) -> StatusCode {
    if *inbox.freezes.lock() {
        std::future::pending::<()>().await;
    }
    let known = query.session_id == "session" && query.token == format!("token-{}", query.file_id);
    let name = inbox.offered.lock().remove(&query.file_id);
    match name.filter(|_| known) {
        Some(name) => {
            inbox.files.lock().insert(name, body.to_vec());
            StatusCode::OK
        }
        None => StatusCode::FORBIDDEN,
    }
}
