//! A report as a Capuchoo recording session: one final segment started by a `manual` trigger, the
//! same shape a Capacitor app's `recorder.report({ note })` produces, so it lands in Recordings →
//! Reports and in the `list_sessions` MCP tool without any server change.

use std::collections::BTreeMap;
use std::io::Write;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde_json::{json, Map, Value};

use super::archive::REPORT_SECTION;

pub const SEGMENT_LIMIT_BYTES: usize = 2 * 1024 * 1024;
pub const HEADER_LIMIT_BYTES: usize = 8 * 1024;
pub const NOTE_LIMIT_CHARS: usize = 1000;
pub const RECORDER_NAME: &str = "capubridge-report/1";
const LOG_EVENT_LIMIT: usize = 300;
const APP_ERRORS_SECTION: &str = "app-errors";
/// Optional parts dropped, in this order, until the compressed segment fits the server's cap.
const SHEDDABLE: [&str; 3] = [
    "capubridge-log",
    "capubridge-target-console",
    "capubridge-failed-requests",
];

pub struct SessionIdentity<'a> {
    pub session_id: &'a str,
    pub app_id: &'a str,
    pub device_id: &'a str,
    pub version: &'a str,
    pub os_version: Option<&'a str>,
    pub webview: Option<&'a str>,
}

pub struct ReportSegment {
    pub header: String,
    pub body: Vec<u8>,
    pub events: usize,
    pub dropped: Vec<String>,
}

struct Event {
    kind: &'static str,
    t: i64,
    data: Value,
}

/// The note Capuchoo shows and searches: what the person wrote, cut to the wire limit.
pub fn report_note(report: &Value) -> Option<String> {
    let field = |name: &str| {
        report
            .get(name)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
    };
    let kind = match field("kind") {
        Some("idea") => "Idea",
        Some("question") => "Question",
        _ => "Problem",
    };
    let text = match (field("title"), field("description")) {
        (Some(title), Some(description)) => format!("[{kind}] {title}\n\n{description}"),
        (Some(title), None) => format!("[{kind}] {title}"),
        (None, Some(description)) => format!("[{kind}] {description}"),
        (None, None) => return None,
    };
    Some(text.chars().take(NOTE_LIMIT_CHARS).collect())
}

fn number(value: &Value, key: &str) -> Option<i64> {
    value.get(key).and_then(Value::as_f64).map(|n| n as i64)
}

fn app_error_events(errors: &Value, now: i64) -> Vec<Event> {
    let Some(list) = errors.as_array() else {
        return Vec::new();
    };
    list.iter()
        .map(|error| {
            let message = error
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("Error");
            let text = match error.get("detail").and_then(Value::as_str) {
                Some(detail) if !detail.is_empty() => format!("{message} ({detail})"),
                _ => message.to_string(),
            };
            Event {
                kind: "console",
                t: number(error, "at").unwrap_or(now),
                data: json!({
                    "level": "error",
                    "text": text,
                    "stack": error.get("stack").cloned().unwrap_or(Value::Null),
                    "source": "console",
                }),
            }
        })
        .collect()
}

/// Rust warnings and errors as console lines, so they sit on the same timeline. The log writes
/// `[YYYY-MM-DD][HH:MM:SS][target][LEVEL] message` in UTC.
fn log_events(log: &str, now: i64) -> Vec<Event> {
    let mut events: Vec<Event> = log
        .lines()
        .filter_map(|line| {
            let level = if line.contains("][ERROR]") {
                "error"
            } else if line.contains("][WARN]") {
                "warn"
            } else {
                return None;
            };
            Some(Event {
                kind: "console",
                t: log_time(line).unwrap_or(now),
                data: json!({ "level": level, "text": line, "stack": null, "source": "console" }),
            })
        })
        .collect();
    if events.len() > LOG_EVENT_LIMIT {
        events.drain(..events.len() - LOG_EVENT_LIMIT);
    }
    events
}

fn log_time(line: &str) -> Option<i64> {
    let date = line.get(1..11)?;
    let time = line.get(13..21)?;
    if line.get(0..1)? != "[" || line.get(11..13)? != "][" {
        return None;
    }
    let mut parts = date.split('-').map(|p| p.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    let mut clock = time.split(':').map(|p| p.parse::<i64>().ok());
    let (hour, minute, second) = (clock.next()??, clock.next()??, clock.next()??);
    let days = days_from_civil(year, month, day);
    Some(((days * 24 + hour) * 60 + minute) * 60_000 + second * 1000)
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's algorithm).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let yoe = year - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn events_for(
    sections: &BTreeMap<String, Value>,
    app_log: Option<&str>,
    note: &Option<String>,
    now: i64,
) -> Vec<Event> {
    let mut events = vec![Event {
        kind: "marker",
        t: now,
        data: json!({ "kind": "trigger", "trigger": "manual", "note": note }),
    }];
    for (name, value) in sections {
        match name.as_str() {
            APP_ERRORS_SECTION => events.extend(app_error_events(value, now)),
            REPORT_SECTION => events.push(marker("capubridge-report", value.clone(), now)),
            other => events.push(marker(section_marker(other), value.clone(), now)),
        }
    }
    if let Some(log) = app_log {
        events.extend(log_events(log, now));
        events.push(marker("capubridge-log", json!({ "text": log }), now));
    }
    events.sort_by_key(|event| event.t);
    events
}

fn section_marker(name: &str) -> &'static str {
    match name {
        "device" => "capubridge-device",
        "steps" => "capubridge-steps",
        "target-console" => "capubridge-target-console",
        "failed-requests" => "capubridge-failed-requests",
        _ => "capubridge-section",
    }
}

fn marker(kind: &str, data: Value, now: i64) -> Event {
    let mut object = Map::new();
    object.insert("kind".into(), Value::String(kind.into()));
    object.insert("data".into(), data);
    Event {
        kind: "marker",
        t: now,
        data: Value::Object(object),
    }
}

fn marker_kind(event: &Event) -> Option<&str> {
    event.data.get("kind").and_then(Value::as_str)
}

fn ndjson(events: &[Event]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    for event in events {
        let line = json!({ "k": event.kind, "t": event.t, "d": event.data });
        serde_json::to_writer(&mut out, &line).map_err(|error| error.to_string())?;
        out.push(b'\n');
    }
    Ok(out)
}

fn gzip(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(bytes)
        .and_then(|()| encoder.finish())
        .map_err(|error| format!("Cannot compress the report: {error}"))
}

/// Builds the segment and its header, shedding the largest optional parts if it would not fit.
pub fn build_segment(
    identity: &SessionIdentity,
    sections: &BTreeMap<String, Value>,
    app_log: Option<&str>,
    now: i64,
) -> Result<ReportSegment, String> {
    let note = sections.get(REPORT_SECTION).and_then(report_note);
    let mut events = events_for(sections, app_log, &note, now);
    let mut dropped = Vec::new();
    let mut shed = SHEDDABLE.iter();
    let (raw, body) = loop {
        let raw = ndjson(&events)?;
        let body = gzip(&raw)?;
        if body.len() <= SEGMENT_LIMIT_BYTES {
            break (raw, body);
        }
        let Some(next) = shed.next() else {
            return Err("The report is too large to send; turn off some attachments".into());
        };
        let before = events.len();
        events.retain(|event| marker_kind(event) != Some(next));
        if events.len() < before {
            dropped.push((*next).to_string());
        }
    };

    let started_at = events.first().map_or(now, |event| event.t.min(now));
    let ended_at = events.last().map_or(now, |event| event.t.max(now));
    let errors = events
        .iter()
        .filter(|event| {
            event.kind == "console"
                && event.data.get("level").and_then(Value::as_str) == Some("error")
        })
        .count();
    let header = json!({
        "session": {
            "sessionId": identity.session_id,
            "appId": identity.app_id,
            "deviceId": identity.device_id,
            "platform": "web",
            "versionName": identity.version,
            "versionCode": null,
            "channel": null,
            "start": "manual",
            "mode": "session",
            "startedAt": started_at,
            "recorder": RECORDER_NAME,
            "device": {
                "model": null,
                "manufacturer": null,
                "osVersion": identity.os_version,
                "webview": identity.webview,
                "screen": null,
            },
            "note": note,
        },
        "segment": {
            "sessionId": identity.session_id,
            "seq": 0,
            "startedAt": started_at,
            "endedAt": ended_at,
            "events": events.len(),
            "bytes": raw.len(),
            "fullSnapshot": false,
            "errors": errors,
            "final": true,
        },
    });
    let header = URL_SAFE_NO_PAD.encode(header.to_string());
    if header.len() > HEADER_LIMIT_BYTES {
        return Err("The report's title and details are too long to send".into());
    }
    Ok(ReportSegment {
        header,
        body,
        events: events.len(),
        dropped,
    })
}

#[cfg(test)]
pub(super) fn decode_header(header: &str) -> Value {
    let bytes = URL_SAFE_NO_PAD.decode(header).expect("base64url header");
    serde_json::from_slice(&bytes).expect("json header")
}

#[cfg(test)]
pub(super) fn log_time_for_test(line: &str) -> Option<i64> {
    log_time(line)
}
