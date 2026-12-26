//! What the receiver needs from the app around it: a place to report to, a clipboard and the
//! list of trusted phones. The app implements it for real; tests implement it in memory.

use std::path::PathBuf;

use image::DynamicImage;
use serde::Serialize;

use super::listener::Peer;
use super::wire::DeviceInfo;

pub enum ClipboardContent {
    Text(String),
    Picture(Box<DynamicImage>),
    File(PathBuf),
}

pub trait ShareDesk: Send + Sync + 'static {
    fn emit(&self, event: ShareEvent);
    fn copy(&self, content: ClipboardContent) -> Result<(), String>;
    fn is_trusted(&self, fingerprint: &str) -> bool;
    /// A share of this phone was accepted.
    fn met(&self, peer: &Peer, info: &DeviceInfo);
    /// A phone says whether it may be sent to. `false` when it is not known here.
    fn introduced(&self, peer: &Peer, info: &DeviceInfo) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FileKind {
    Picture,
    Video,
    Audio,
    Text,
    Other,
}

impl FileKind {
    pub fn of(mime: &str) -> Self {
        match mime.split('/').next().unwrap_or_default() {
            "image" => Self::Picture,
            "video" => Self::Video,
            "audio" => Self::Audio,
            "text" => Self::Text,
            _ => Self::Other,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CopiedAs {
    Text,
    Picture,
    File,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CloseReason {
    Declined,
    CancelledByPhone,
    CancelledHere,
    Expired,
    Failed,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SenderView {
    pub name: String,
    pub model: Option<String>,
    /// Whether the phone proved who it is, so it can be trusted from now on.
    pub recognisable: bool,
    pub trusted: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OfferedFileView {
    pub name: String,
    pub size: u64,
    pub kind: FileKind,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArrivedFile {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub kind: FileKind,
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ShareEvent {
    Offered {
        id: String,
        sender: SenderView,
        text: Option<String>,
        files: Vec<OfferedFileView>,
        file_count: usize,
        total_bytes: u64,
        needs_answer: bool,
    },
    Progress {
        id: String,
        received_bytes: u64,
        total_bytes: u64,
    },
    Arrived {
        id: String,
        text: Option<String>,
        files: Vec<ArrivedFile>,
        failed_count: usize,
        copied: Option<CopiedAs>,
        copy_error: Option<String>,
    },
    Closed {
        id: String,
        reason: CloseReason,
    },
}
