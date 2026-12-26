//! The requests a phone makes to share something with this computer.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::StreamExt;

use super::conclude;
use super::desk::{CloseReason, FileKind, OfferedFileView, SenderView, ShareDesk, ShareEvent};
use super::incoming_file::{FileProblem, IncomingFile};
use super::listener::Peer;
use super::registry::{Answer, Registry};
use super::transfer::Transfer;
use super::wire::{
    CancelQuery, DeviceInfo, OfferedFile, PrepareRequest, PrepareResponse, UploadQuery,
    CANCEL_PATH, INFO_PATH, PREPARE_PATH, REGISTER_PATH, UPLOAD_PATH,
};

const MAX_OFFER_BYTES: usize = 4 * 1024 * 1024;
const MAX_FILES: usize = 2000;
const MAX_LISTED_FILES: usize = 40;
const MAX_NAME_CHARS: usize = 80;

pub struct Timing {
    pub answer: Duration,
    pub chunk: Duration,
    pub idle: Duration,
}

impl Default for Timing {
    fn default() -> Self {
        Self {
            answer: Duration::from_secs(120),
            chunk: Duration::from_secs(30),
            idle: Duration::from_secs(45),
        }
    }
}

pub struct Reception {
    pub this_device: DeviceInfo,
    pub folder: PathBuf,
    pub desk: Arc<dyn ShareDesk>,
    pub registry: Registry,
    pub timing: Timing,
}

type Shared = State<Arc<Reception>>;

pub fn router(reception: Arc<Reception>) -> Router {
    Router::new()
        .route(REGISTER_PATH, post(register))
        .route(INFO_PATH, get(this_device))
        .route(
            PREPARE_PATH,
            post(prepare).layer(DefaultBodyLimit::max(MAX_OFFER_BYTES)),
        )
        .route(UPLOAD_PATH, post(upload).layer(DefaultBodyLimit::disable()))
        .route(CANCEL_PATH, post(cancel))
        .with_state(reception)
}

async fn this_device(State(reception): Shared) -> Json<DeviceInfo> {
    Json(reception.this_device.clone())
}

/// Any device may ask who this is. The helper also says here whether it may be sent to, which
/// only counts when the connection proved who it is.
async fn register(
    State(reception): Shared,
    ConnectInfo(peer): ConnectInfo<Peer>,
    body: Bytes,
) -> Response {
    let introduced = serde_json::from_slice::<DeviceInfo>(&body)
        .ok()
        .filter(|info| info.receives.is_some());
    if let Some(info) = introduced {
        let proven = peer
            .fingerprint
            .as_deref()
            .is_some_and(|proven| proven.eq_ignore_ascii_case(&info.fingerprint));
        if !proven || !reception.desk.introduced(&peer, &info) {
            return StatusCode::FORBIDDEN.into_response();
        }
    }
    Json(reception.this_device.clone()).into_response()
}

/// Closes a share whose phone hung up before it was answered.
struct WaitingGuard {
    reception: Arc<Reception>,
    id: Option<String>,
}

impl WaitingGuard {
    fn disarm(mut self) {
        self.id = None;
    }
}

impl Drop for WaitingGuard {
    fn drop(&mut self) {
        if let Some(id) = self.id.take() {
            self.reception.registry.forget(&id);
            self.reception.desk.emit(ShareEvent::Closed {
                id,
                reason: CloseReason::CancelledByPhone,
            });
        }
    }
}

async fn prepare(
    State(reception): Shared,
    ConnectInfo(peer): ConnectInfo<Peer>,
    Json(request): Json<PrepareRequest>,
) -> Response {
    if request.files.is_empty() || request.files.len() > MAX_FILES {
        return StatusCode::BAD_REQUEST.into_response();
    }
    let claims_other_identity = peer
        .fingerprint
        .as_deref()
        .is_some_and(|proven| !proven.eq_ignore_ascii_case(&request.info.fingerprint));
    if claims_other_identity {
        return StatusCode::FORBIDDEN.into_response();
    }
    let trusted = peer
        .fingerprint
        .as_deref()
        .is_some_and(|fingerprint| reception.desk.is_trusted(fingerprint));

    let Ok(opened) = reception.registry.open(peer.clone()) else {
        return StatusCode::CONFLICT.into_response();
    };
    if let Some(earlier) = opened.replaced {
        tokio::spawn(conclude::files(
            reception.desk.clone(),
            earlier,
            CloseReason::Expired,
        ));
    }
    let id = opened.id;
    let guard = WaitingGuard {
        reception: reception.clone(),
        id: Some(id.clone()),
    };
    let text = request.message().map(str::to_owned);
    reception
        .desk
        .emit(offer_event(&id, &request, text.clone(), &peer, trusted));

    let answer = if trusted {
        Answer::Accept
    } else {
        match tokio::time::timeout(reception.timing.answer, opened.answer).await {
            Ok(Ok(answer)) => answer,
            Ok(Err(_)) => Answer::Decline,
            Err(_) => {
                guard.disarm();
                return refuse(&reception, id, CloseReason::Expired);
            }
        }
    };
    guard.disarm();
    match answer {
        Answer::Accept => reception.desk.met(&peer, &request.info),
        Answer::Decline => return refuse(&reception, id, CloseReason::Declined),
        Answer::CancelledHere => return refuse(&reception, id, CloseReason::CancelledHere),
        Answer::CancelledByPhone => {
            return refuse(&reception, id, CloseReason::CancelledByPhone);
        }
    }

    if let Some(text) = text {
        reception.registry.forget(&id);
        conclude::text(reception.desk.clone(), id, text).await;
        return StatusCode::NO_CONTENT.into_response();
    }
    let transfer = Arc::new(Transfer::new(id.clone(), peer, request.files));
    let files = transfer.tokens();
    reception.registry.begin(transfer.clone());
    tokio::spawn(close_when_idle(reception, transfer));
    Json(PrepareResponse {
        session_id: id,
        files,
    })
    .into_response()
}

fn refuse(reception: &Reception, id: String, reason: CloseReason) -> Response {
    reception.registry.forget(&id);
    reception.desk.emit(ShareEvent::Closed { id, reason });
    StatusCode::FORBIDDEN.into_response()
}

fn offer_event(
    id: &str,
    request: &PrepareRequest,
    text: Option<String>,
    peer: &Peer,
    trusted: bool,
) -> ShareEvent {
    let mut offers: Vec<&OfferedFile> = request.files.values().collect();
    offers.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    let files = if text.is_some() {
        Vec::new()
    } else {
        offers
            .iter()
            .take(MAX_LISTED_FILES)
            .map(|file| OfferedFileView {
                name: short(&file.file_name, MAX_NAME_CHARS * 2),
                size: file.size,
                kind: FileKind::of(&file.file_type),
            })
            .collect()
    };
    ShareEvent::Offered {
        id: id.into(),
        sender: SenderView {
            name: short(&request.info.alias, MAX_NAME_CHARS),
            model: request
                .info
                .device_model
                .as_deref()
                .map(|model| short(model, MAX_NAME_CHARS)),
            recognisable: peer.fingerprint.is_some(),
            trusted,
        },
        file_count: if text.is_some() { 0 } else { offers.len() },
        total_bytes: offers
            .iter()
            .fold(0_u64, |sum, file| sum.saturating_add(file.size)),
        text,
        files,
        needs_answer: !trusted,
    }
}

fn short(text: &str, max_chars: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control())
        .take(max_chars)
        .collect()
}

/// Marks a file failed when its request ends early, for example because the phone left.
struct ArrivingGuard {
    reception: Arc<Reception>,
    transfer: Arc<Transfer>,
    file_id: String,
    done: bool,
}

impl ArrivingGuard {
    fn saved(mut self, path: PathBuf) {
        self.done = true;
        self.transfer.saved(&self.file_id, path);
        self.conclude_if_settled();
    }

    fn conclude_if_settled(&self) {
        if self.transfer.is_settled() && self.reception.registry.take(&self.transfer.id).is_some() {
            tokio::spawn(conclude::files(
                self.reception.desk.clone(),
                self.transfer.clone(),
                CloseReason::Failed,
            ));
        }
    }
}

impl Drop for ArrivingGuard {
    fn drop(&mut self) {
        if !self.done {
            self.transfer.failed(&self.file_id);
            self.conclude_if_settled();
        }
    }
}

async fn upload(
    State(reception): Shared,
    ConnectInfo(peer): ConnectInfo<Peer>,
    Query(query): Query<UploadQuery>,
    body: Body,
) -> StatusCode {
    let Some(transfer) = reception.registry.receiving(&query.session_id, &peer) else {
        return StatusCode::FORBIDDEN;
    };
    let Some(offer) = transfer.claim(&query.file_id, &query.token) else {
        return StatusCode::FORBIDDEN;
    };
    let guard = ArrivingGuard {
        reception: reception.clone(),
        transfer: transfer.clone(),
        file_id: query.file_id,
        done: false,
    };
    let received = tokio::select! {
        () = transfer.stop.cancelled() => return StatusCode::FORBIDDEN,
        received = receive(&reception, &transfer, offer, body) => received,
    };
    match received {
        Ok(path) => {
            guard.saved(path);
            StatusCode::OK
        }
        Err(problem) => {
            log::warn!("[nearby-share] a file did not arrive: {problem:?}");
            match problem {
                FileProblem::Checksum => StatusCode::UNPROCESSABLE_ENTITY,
                FileProblem::TooLong | FileProblem::Incomplete => StatusCode::BAD_REQUEST,
                FileProblem::Disk(_) => StatusCode::INTERNAL_SERVER_ERROR,
            }
        }
    }
}

async fn receive(
    reception: &Reception,
    transfer: &Transfer,
    offer: OfferedFile,
    body: Body,
) -> Result<PathBuf, FileProblem> {
    let mut file = IncomingFile::create(
        &reception.folder,
        &offer.file_name,
        offer.size,
        offer.sha256,
    )
    .await?;
    let mut chunks = body.into_data_stream();
    loop {
        match tokio::time::timeout(reception.timing.chunk, chunks.next()).await {
            Ok(Some(Ok(chunk))) => {
                file.write(&chunk).await?;
                if let Some(received_bytes) = transfer.received(chunk.len() as u64) {
                    reception.desk.emit(ShareEvent::Progress {
                        id: transfer.id.clone(),
                        received_bytes,
                        total_bytes: transfer.total_bytes,
                    });
                }
            }
            Ok(None) => return file.finish().await,
            Ok(Some(Err(_))) | Err(_) => return Err(FileProblem::Incomplete),
        }
    }
}

async fn cancel(
    State(reception): Shared,
    ConnectInfo(peer): ConnectInfo<Peer>,
    Query(query): Query<CancelQuery>,
) -> StatusCode {
    let receiving = query
        .session_id
        .as_deref()
        .and_then(|id| reception.registry.receiving(id, &peer));
    match receiving {
        Some(transfer) => stop_transfer(&reception, &transfer.id, CloseReason::CancelledByPhone),
        None => {
            reception.registry.withdraw(&peer);
        }
    }
    StatusCode::OK
}

/// Ends a share whose files are arriving; what already arrived is kept and reported.
pub fn stop_transfer(reception: &Reception, id: &str, reason: CloseReason) {
    if let Some(transfer) = reception.registry.take(id) {
        transfer.stop.cancel();
        tokio::spawn(conclude::files(reception.desk.clone(), transfer, reason));
    }
}

async fn close_when_idle(reception: Arc<Reception>, transfer: Arc<Transfer>) {
    let idle = reception.timing.idle;
    loop {
        let left = idle.saturating_sub(transfer.idle_for());
        if left.is_zero() {
            stop_transfer(&reception, &transfer.id, CloseReason::Expired);
            return;
        }
        tokio::select! {
            () = transfer.stop.cancelled() => return,
            () = tokio::time::sleep(left) => {}
        }
        if reception
            .registry
            .receiving(&transfer.id, &transfer.peer)
            .is_none()
        {
            return;
        }
    }
}
