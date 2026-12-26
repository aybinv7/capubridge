//! Counts what goes over, and notices when to give up: because it was stopped here, or because
//! nothing moves any more.

use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use futures_util::{StreamExt, TryStreamExt};
use http_body_util::{BodyExt, StreamBody};
use hyper::body::Frame;
use parking_lot::Mutex;
use tokio::fs::File;
use tokio::io::AsyncReadExt;
use tokio_util::io::ReaderStream;

use super::link::PhoneBody;

const LOOK_EVERY: Duration = Duration::from_millis(80);
const CHUNK_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GaveUp {
    Stopped,
    Stalled,
}

pub struct Meter {
    sent: AtomicU64,
    moved: Mutex<Instant>,
    stop: Arc<AtomicBool>,
    patience: Duration,
}

impl Meter {
    pub fn new(stop: Arc<AtomicBool>, patience: Duration) -> Arc<Self> {
        Arc::new(Self {
            sent: AtomicU64::new(0),
            moved: Mutex::new(Instant::now()),
            stop,
            patience,
        })
    }

    pub fn sent(&self) -> u64 {
        self.sent.load(Ordering::Relaxed)
    }

    pub fn add(&self, bytes: u64) {
        self.sent.fetch_add(bytes, Ordering::Relaxed);
        *self.moved.lock() = Instant::now();
    }

    pub fn is_stopped(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Ends once the send has to be given up, and calls `tell` regularly until then.
    pub async fn watch(&self, tell: &mut (dyn FnMut(u64) + Send)) -> GaveUp {
        *self.moved.lock() = Instant::now();
        loop {
            tokio::time::sleep(LOOK_EVERY).await;
            if self.is_stopped() {
                return GaveUp::Stopped;
            }
            if self.moved.lock().elapsed() > self.patience {
                return GaveUp::Stalled;
            }
            tell(self.sent());
        }
    }

    /// The first `size` bytes of a file, counted as they leave.
    pub fn content(self: &Arc<Self>, file: File, size: u64) -> PhoneBody {
        let meter = self.clone();
        let chunks = ReaderStream::with_capacity(file.take(size), CHUNK_BYTES)
            .inspect_ok(move |chunk| meter.add(chunk.len() as u64))
            .map(|chunk| chunk.map(Frame::data));
        StreamBody::new(chunks).boxed_unsync()
    }
}

/// Opens a file that still has the size it was offered with.
pub async fn open(path: &Path, size: u64) -> io::Result<File> {
    let file = File::open(path).await?;
    if file.metadata().await?.len() != size {
        return Err(io::Error::other("it changed in the meantime"));
    }
    Ok(file)
}
