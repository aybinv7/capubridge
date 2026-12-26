//! Sends a drop, or a text, to one phone.

use std::collections::HashMap;
use std::sync::Arc;

use super::link::PhoneLink;
use super::meter::{open, GaveUp, Meter};
use super::trouble::Trouble;
use crate::device_send::{name_of, Plan, PlannedFile, Progress, SendReport};
use crate::nearby_share::{DeviceInfo, OfferedFile, PrepareRequest};

pub async fn send_text(
    link: &mut PhoneLink,
    computer: DeviceInfo,
    text: String,
) -> Result<(), Trouble> {
    let message = OfferedFile {
        id: "0".into(),
        file_name: "text.txt".into(),
        size: text.len() as u64,
        file_type: "text/plain".into(),
        sha256: None,
        preview: Some(text),
    };
    let offer = PrepareRequest {
        info: computer,
        files: HashMap::from([(message.id.clone(), message)]),
    };
    link.offer(&offer).await.map(|_| ())
}

/// One file this computer cannot read does not hold back the others. The phone reports what
/// arrived once all is there or the connection ends, so dropping the link is enough to stop.
pub async fn send_files(
    link: &mut PhoneLink,
    computer: DeviceInfo,
    plan: Plan,
    meter: Arc<Meter>,
    on_progress: &mut (dyn FnMut(Progress) + Send),
) -> Result<SendReport, Trouble> {
    let total_bytes = plan.total_bytes;
    let mut tell = |sent: u64| {
        on_progress(Progress {
            sent_bytes: sent.min(total_bytes),
            total_bytes,
        });
    };
    tell(0);
    let offer = PrepareRequest {
        info: computer,
        files: plan.files.iter().enumerate().map(offered).collect(),
    };
    let accepted = link.offer(&offer).await?.ok_or(Trouble::NotAllowed)?;
    let mut report = SendReport {
        file_count: plan.files.len(),
        total_bytes,
        names: plan.names,
        ..SendReport::default()
    };
    for (index, file) in plan.files.iter().enumerate() {
        if meter.is_stopped() {
            report.stopped = true;
            return Ok(report);
        }
        let source = match open(&file.source, file.size).await {
            Ok(source) => source,
            Err(error) => {
                log::warn!("[nearby-send] a file could not be read: {error}");
                report.unreadable.push(name_of(&file.source));
                meter.add(file.size);
                continue;
            }
        };
        let content = meter.content(source, file.size);
        let id = index.to_string();
        let kept = tokio::select! {
            kept = link.upload(&accepted, &id, file.size, content) => kept?,
            gave_up = meter.watch(&mut tell) => match gave_up {
                GaveUp::Stopped => {
                    report.stopped = true;
                    return Ok(report);
                }
                GaveUp::Stalled => return Err(Trouble::Lost),
            },
        };
        report.sent_count += usize::from(kept);
        tell(meter.sent());
    }
    Ok(report)
}

fn offered((index, file): (usize, &PlannedFile)) -> (String, OfferedFile) {
    let id = index.to_string();
    let offer = OfferedFile {
        id: id.clone(),
        file_name: file.target.clone(),
        size: file.size,
        file_type: "application/octet-stream".into(),
        sha256: None,
        preview: None,
    };
    (id, offer)
}
