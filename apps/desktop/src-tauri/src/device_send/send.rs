//! Sends a drop file by file. One unreadable file does not hold back the others; a phone that
//! stops answering ends the whole send.

use std::fs::File;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use super::arrival_card::Arrival;
use super::metered::{Interruption, Metered};
use super::phone_names::FreeNames;
use super::plan::{name_of, plan};

/// The folder on the phone that receives. Paths are relative to it.
pub trait PhoneFolder {
    fn names(&mut self) -> Result<Vec<String>, String>;
    fn put(&mut self, source: &mut dyn Read, path: &str) -> Result<(), String>;
    /// Removes what is left of a file that did not arrive whole.
    fn discard(&mut self, path: &str);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    pub sent_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendReport {
    pub stopped: bool,
    pub sent_count: usize,
    pub file_count: usize,
    pub total_bytes: u64,
    /// What was dropped, under the names it has on the phone.
    pub names: Vec<String>,
    /// Files this computer could not read.
    pub unreadable: Vec<String>,
    /// The helper on the phone shows what arrived.
    pub shown_on_phone: bool,
    #[serde(skip)]
    pub arrival: Arrival,
}

impl SendReport {
    /// Notes a file by what was dropped: itself, or the folder it came in.
    fn arrived(&mut self, target: &str) {
        self.sent_count += 1;
        match target.split_once('/') {
            Some((folder, _)) => {
                if self.arrival.folders.iter().all(|known| known != folder) {
                    self.arrival.folders.push(folder.into());
                }
            }
            None => self.arrival.files.push(target.into()),
        }
    }
}

pub fn send(
    phone: &mut dyn PhoneFolder,
    sources: &[PathBuf],
    stop: &AtomicBool,
    on_progress: &mut dyn FnMut(Progress),
) -> Result<SendReport, String> {
    let mut free = FreeNames::new(phone.names()?);
    let plan = plan(sources, &mut free)?;
    let total_bytes = plan.total_bytes;
    let mut report = SendReport {
        file_count: plan.files.len(),
        total_bytes,
        names: plan.names,
        ..SendReport::default()
    };
    let mut finished_bytes = 0;
    on_progress(Progress {
        sent_bytes: 0,
        total_bytes,
    });

    for file in &plan.files {
        if stop.load(Ordering::Relaxed) {
            report.stopped = true;
            break;
        }
        let source = match File::open(&file.source) {
            Ok(source) => source,
            Err(error) => {
                log::warn!("[device-send] a file could not be opened: {error}");
                report.unreadable.push(name_of(&file.source));
                finished_bytes += file.size;
                continue;
            }
        };
        let mut read = 0;
        let mut count = |bytes: u64| {
            read += bytes;
            on_progress(Progress {
                sent_bytes: finished_bytes + read.min(file.size),
                total_bytes,
            });
        };
        let mut metered = Metered::new(source, stop, &mut count);
        let outcome = phone.put(&mut metered, &file.target);
        match (metered.into_interruption(), outcome) {
            (Some(Interruption::Stopped), _) => {
                phone.discard(&file.target);
                report.stopped = true;
                break;
            }
            (Some(Interruption::Unreadable(error)), _) => {
                log::warn!("[device-send] a file could not be read: {error}");
                phone.discard(&file.target);
                report.unreadable.push(name_of(&file.source));
            }
            (None, Ok(())) => report.arrived(&file.target),
            (None, Err(error)) => {
                phone.discard(&file.target);
                return Err(error);
            }
        }
        finished_bytes += file.size;
    }
    Ok(report)
}
