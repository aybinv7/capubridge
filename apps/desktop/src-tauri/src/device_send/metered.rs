//! Reads a file while counting what goes by, and stops when asked to.

use std::io::{self, Read};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Interruption {
    Stopped,
    Unreadable(String),
}

pub struct Metered<'a, R> {
    source: R,
    stop: &'a AtomicBool,
    on_bytes: &'a mut dyn FnMut(u64),
    interruption: Option<Interruption>,
}

impl<'a, R: Read> Metered<'a, R> {
    pub fn new(source: R, stop: &'a AtomicBool, on_bytes: &'a mut dyn FnMut(u64)) -> Self {
        Self {
            source,
            stop,
            on_bytes,
            interruption: None,
        }
    }

    /// Why reading ended early, which the phone's side of the copy cannot tell.
    pub fn into_interruption(self) -> Option<Interruption> {
        self.interruption
    }
}

impl<R: Read> Read for Metered<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.stop.load(Ordering::Relaxed) {
            self.interruption = Some(Interruption::Stopped);
            return Err(io::Error::other("stopped"));
        }
        match self.source.read(buffer) {
            Ok(count) => {
                (self.on_bytes)(count as u64);
                Ok(count)
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => Err(error),
            Err(error) => {
                self.interruption = Some(Interruption::Unreadable(error.to_string()));
                Err(error)
            }
        }
    }
}
