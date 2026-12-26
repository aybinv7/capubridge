//! The end of a share: what was saved goes to the clipboard when it is a single picture, and
//! the app hears what arrived.

use std::path::Path;
use std::sync::Arc;

use super::desk::{
    ArrivedFile, ClipboardContent, CloseReason, CopiedAs, FileKind, ShareDesk, ShareEvent,
};
use super::pictures;
use super::transfer::{SavedFile, Transfer};

const MAX_THUMBNAILS: usize = 3;

struct Copy {
    copied: Option<CopiedAs>,
    error: Option<String>,
}

impl Copy {
    const NONE: Self = Self {
        copied: None,
        error: None,
    };

    fn from(result: Result<(), String>, copied: CopiedAs) -> Self {
        match result {
            Ok(()) => Self {
                copied: Some(copied),
                error: None,
            },
            Err(error) => {
                log::warn!("[nearby-share] could not fill the clipboard: {error}");
                Self {
                    copied: None,
                    error: Some(error),
                }
            }
        }
    }
}

/// Reports a finished share. `reason` is what to say when nothing at all was saved.
pub async fn files(desk: Arc<dyn ShareDesk>, transfer: Arc<Transfer>, reason: CloseReason) {
    let (saved, failed_count) = transfer.outcome();
    let id = transfer.id.clone();
    if saved.is_empty() {
        desk.emit(ShareEvent::Closed { id, reason });
        return;
    }
    let reporting = desk.clone();
    let prepared = tokio::task::spawn_blocking(move || prepare(&*desk, saved, failed_count)).await;
    match prepared {
        Ok((files, copy)) => reporting.emit(ShareEvent::Arrived {
            id,
            text: None,
            files,
            failed_count,
            copied: copy.copied,
            copy_error: copy.error,
        }),
        Err(error) => {
            log::error!("[nearby-share] could not present what arrived: {error}");
            reporting.emit(ShareEvent::Closed {
                id,
                reason: CloseReason::Failed,
            });
        }
    }
}

pub async fn text(desk: Arc<dyn ShareDesk>, id: String, text: String) {
    let copying = desk.clone();
    let content = text.clone();
    let result = tokio::task::spawn_blocking(move || copying.copy(ClipboardContent::Text(content)))
        .await
        .unwrap_or_else(|error| Err(error.to_string()));
    let copy = Copy::from(result, CopiedAs::Text);
    desk.emit(ShareEvent::Arrived {
        id,
        text: Some(text),
        files: Vec::new(),
        failed_count: 0,
        copied: copy.copied,
        copy_error: copy.error,
    });
}

fn prepare(
    desk: &dyn ShareDesk,
    saved: Vec<SavedFile>,
    failed_count: usize,
) -> (Vec<ArrivedFile>, Copy) {
    let single = saved.len() == 1 && failed_count == 0;
    let mut copy = Copy::NONE;
    let mut thumbnails = 0;
    let files = saved
        .into_iter()
        .map(|file| {
            let mut thumbnail = None;
            if file.kind == FileKind::Picture && thumbnails < MAX_THUMBNAILS {
                thumbnails += 1;
                let picture = pictures::read_upright(&file.path);
                thumbnail = picture.as_ref().and_then(pictures::thumbnail);
                if single {
                    copy = match picture {
                        Some(picture) => Copy::from(
                            desk.copy(ClipboardContent::Picture(Box::new(picture))),
                            CopiedAs::Picture,
                        ),
                        None => Copy::from(
                            desk.copy(ClipboardContent::File(file.path.clone())),
                            CopiedAs::File,
                        ),
                    };
                }
            }
            ArrivedFile {
                name: file_name(&file.path),
                path: file.path.to_string_lossy().into_owned(),
                size: file.size,
                kind: file.kind,
                thumbnail,
            }
        })
        .collect();
    (files, copy)
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}
