//! The shares in progress: those waiting for an answer and those whose files are arriving.

use std::collections::HashMap;
use std::sync::Arc;

use parking_lot::Mutex;
use tokio::sync::oneshot;

use super::listener::Peer;
use super::transfer::Transfer;

const MAX_SHARES: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Accept,
    Decline,
    CancelledHere,
    CancelledByPhone,
}

enum Share {
    Waiting {
        peer: Peer,
        answer: oneshot::Sender<Answer>,
    },
    Receiving(Arc<Transfer>),
}

impl Share {
    fn peer(&self) -> &Peer {
        match self {
            Self::Waiting { peer, .. } => peer,
            Self::Receiving(transfer) => &transfer.peer,
        }
    }
}

pub struct Opened {
    pub id: String,
    pub answer: oneshot::Receiver<Answer>,
    /// An earlier share of the same phone that had gone quiet and made room for this one.
    pub replaced: Option<Arc<Transfer>>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Busy;

#[derive(Default)]
pub struct Registry {
    shares: Mutex<HashMap<String, Share>>,
}

impl Registry {
    /// Makes room for a new share. A phone has one at a time, so it cannot flood the screen.
    pub fn open(&self, peer: Peer) -> Result<Opened, Busy> {
        let mut shares = self.shares.lock();
        let earlier = shares
            .iter()
            .find(|(_, share)| share.peer() == &peer)
            .map(|(id, share)| {
                let idle = matches!(share, Share::Receiving(transfer) if transfer.is_idle());
                (id.clone(), idle)
            });
        let replaced = match earlier {
            Some((_, false)) => return Err(Busy),
            Some((id, true)) => match shares.remove(&id) {
                Some(Share::Receiving(transfer)) => Some(transfer),
                _ => None,
            },
            None => None,
        };
        if shares.len() >= MAX_SHARES {
            return Err(Busy);
        }
        let id = uuid::Uuid::new_v4().to_string();
        let (answer, receiver) = oneshot::channel();
        shares.insert(id.clone(), Share::Waiting { peer, answer });
        Ok(Opened {
            id,
            answer: receiver,
            replaced,
        })
    }

    /// Answers a waiting share. `false` when it is no longer waiting.
    pub fn answer(&self, id: &str, answer: Answer) -> bool {
        let mut shares = self.shares.lock();
        if !matches!(shares.get(id), Some(Share::Waiting { .. })) {
            return false;
        }
        match shares.remove(id) {
            Some(Share::Waiting { answer: sender, .. }) => sender.send(answer).is_ok(),
            _ => false,
        }
    }

    pub fn waiting_fingerprint(&self, id: &str) -> Option<String> {
        match self.shares.lock().get(id) {
            Some(Share::Waiting { peer, .. }) => peer.fingerprint.clone(),
            _ => None,
        }
    }

    /// Withdraws the waiting share of a phone that no longer wants it, whatever its id: the
    /// phone only learns the id once it was accepted.
    pub fn withdraw(&self, peer: &Peer) -> bool {
        let waiting = self
            .shares
            .lock()
            .iter()
            .find(|(_, share)| matches!(share, Share::Waiting { peer: of, .. } if of == peer))
            .map(|(id, _)| id.clone());
        waiting.is_some_and(|id| self.answer(&id, Answer::CancelledByPhone))
    }

    pub fn begin(&self, transfer: Arc<Transfer>) {
        self.shares
            .lock()
            .insert(transfer.id.clone(), Share::Receiving(transfer));
    }

    pub fn receiving(&self, id: &str, peer: &Peer) -> Option<Arc<Transfer>> {
        match self.shares.lock().get(id) {
            Some(Share::Receiving(transfer)) if &transfer.peer == peer => Some(transfer.clone()),
            _ => None,
        }
    }

    /// Takes a receiving share out. Only one caller gets it, and that one concludes it.
    pub fn take(&self, id: &str) -> Option<Arc<Transfer>> {
        let mut shares = self.shares.lock();
        if !matches!(shares.get(id), Some(Share::Receiving(_))) {
            return None;
        }
        match shares.remove(id) {
            Some(Share::Receiving(transfer)) => Some(transfer),
            _ => None,
        }
    }

    pub fn forget(&self, id: &str) -> bool {
        self.shares.lock().remove(id).is_some()
    }

    pub fn drain(&self) -> Vec<Arc<Transfer>> {
        self.shares
            .lock()
            .drain()
            .filter_map(|(_, share)| match share {
                Share::Receiving(transfer) => Some(transfer),
                Share::Waiting { answer, .. } => {
                    let _ = answer.send(Answer::Decline);
                    None
                }
            })
            .collect()
    }
}
