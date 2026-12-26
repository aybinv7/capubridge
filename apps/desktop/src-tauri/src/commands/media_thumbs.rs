use adb_client::{server_device::ADBServerDevice, ADBDeviceExt};
use base64::{engine::general_purpose, Engine};
use serde::{Deserialize, Serialize};
use tauri::ipc::Response;

use crate::blocking::run_blocking;
use crate::commands::adb::get_adb_device;
use crate::commands::files::shell_escape;

const MAX_BATCH: usize = 12;
const EMULATED_ROOT: &str = "/storage/emulated";
const WORK_DIR: &str = "/data/local/tmp/capubridge";
const NO_ROWS: &str = "No result found";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Image,
    Video,
}

impl MediaKind {
    fn from_media_type(value: &str) -> Option<Self> {
        match value {
            "1" => Some(Self::Image),
            "3" => Some(Self::Video),
            _ => None,
        }
    }

    fn collection(self) -> &'static str {
        match self {
            Self::Image => "images",
            Self::Video => "video",
        }
    }

    /// The public folder whose `.thumbnails` Android's media provider writes to.
    fn thumbnail_folder(self) -> &'static str {
        match self {
            Self::Image => "Pictures",
            Self::Video => "Movies",
        }
    }
}

/// What Android's media store knows about one picture or video of a folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaEntry {
    pub id: u64,
    pub name: String,
    pub kind: MediaKind,
    pub duration_ms: Option<u64>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct MediaRef {
    pub id: u64,
    pub kind: MediaKind,
}

/// A folder the media store can index, under the real path it records.
#[derive(Debug, Clone, PartialEq, Eq)]
struct SharedFolder {
    path: String,
    user: u32,
}

/// Resolves the shared-storage aliases to the path the media store records;
/// `None` for folders it never indexes, such as `/data`.
fn shared_folder(path: &str) -> Option<SharedFolder> {
    let trimmed = path.trim().trim_end_matches('/');
    let owner = format!("{EMULATED_ROOT}/0");
    let real = ["/sdcard", "/storage/self/primary"]
        .iter()
        .find_map(|alias| {
            let rest = trimmed.strip_prefix(alias)?;
            (rest.is_empty() || rest.starts_with('/')).then(|| format!("{owner}{rest}"))
        })
        .unwrap_or_else(|| trimmed.to_string());

    let below_storage = real.strip_prefix("/storage/")?;
    let mut parts = below_storage.split('/');
    let volume = parts.next().filter(|part| !part.is_empty())?;
    let user = match volume {
        "self" => return None,
        "emulated" => parts.next()?.parse::<u32>().ok()?,
        _ => 0,
    };
    Some(SharedFolder { path: real, user })
}

/// Lists the pictures and videos directly inside `folder`. `_data` comes last
/// so a comma in a file name cannot be read as the next column.
fn index_command(folder: &SharedFolder) -> String {
    let sql_path = folder.path.replace('\'', "''");
    let filter = format!(
        "media_type IN (1,3) AND _data LIKE '{sql_path}/%' AND _data NOT LIKE '{sql_path}/%/%'"
    );
    format!(
        "content query --user {} --uri content://media/external/file \
         --projection _id:media_type:duration:width:height:orientation:_data --where '{}'",
        folder.user,
        shell_escape(&filter)
    )
}

fn parse_index_row(line: &str, folder: &str) -> Option<MediaEntry> {
    let row = line.trim_end_matches('\r').strip_prefix("Row: ")?;
    let (_, columns) = row.split_once(' ')?;
    let (facts, path) = columns.split_once(", _data=")?;
    let name = path.strip_prefix(folder)?.strip_prefix('/')?;
    if name.is_empty() || name.contains('/') {
        return None;
    }

    let column = |key: &str| {
        facts
            .split(", ")
            .find_map(|pair| pair.strip_prefix(key)?.strip_prefix('='))
            .filter(|value| *value != "NULL")
    };
    let sideways = matches!(column("orientation"), Some("90" | "270"));
    let width = column("width").and_then(|value| value.parse().ok());
    let height = column("height").and_then(|value| value.parse().ok());
    let (width, height) = if sideways {
        (height, width)
    } else {
        (width, height)
    };

    Some(MediaEntry {
        id: column("_id")?.parse().ok()?,
        name: name.to_string(),
        kind: MediaKind::from_media_type(column("media_type")?)?,
        duration_ms: column("duration")
            .and_then(|value| value.parse().ok())
            .filter(|duration| *duration > 0),
        width,
        height,
    })
}

fn parse_index(stdout: &str, stderr: &str, folder: &str) -> Result<Vec<MediaEntry>, String> {
    let entries: Vec<MediaEntry> = stdout
        .lines()
        .filter_map(|line| parse_index_row(line, folder))
        .collect();
    let answered = stdout.contains("Row: ") || stdout.contains(NO_ROWS);
    if answered || stderr.trim().is_empty() {
        return Ok(entries);
    }
    let reason = stderr.lines().next().unwrap_or("unknown error").trim();
    Err(format!("Android's media store did not answer: {reason}"))
}

/// Reads thumbnails Android already made and has the media provider make the
/// missing ones, all at once: each `content read` starts its own runtime, so
/// running them one after another costs seconds per batch.
fn thumbnails_script(user: u32, items: &[MediaRef]) -> String {
    let mut make = String::new();
    let mut print = String::new();
    for MediaRef { id, kind } in items {
        let cached = format!(
            "{EMULATED_ROOT}/{user}/{}/.thumbnails/{id}.jpg",
            kind.thumbnail_folder()
        );
        let uri = format!(
            "content://media/external/{}/media/{id}/thumbnail",
            kind.collection()
        );
        make.push_str(&format!(
            "[ -s {cached} ] || content read --user {user} --uri {uri} > \"$T/{id}\" 2>/dev/null &\n"
        ));
        print.push_str(&format!(
            "printf '{id} '; if [ -s {cached} ]; then base64 {cached}; else base64 \"$T/{id}\"; fi 2>/dev/null | tr -d '\\n'; echo\n"
        ));
    }
    format!("T={WORK_DIR}/thumbs-$$\nmkdir -p \"$T\"\n{make}wait\n{print}rm -rf \"$T\"\n")
}

fn is_picture(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8, 0xFF])
        || bytes.starts_with(b"\x89PNG")
        || (bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP".as_slice()))
}

fn thumbnail_of(stdout: &str, id: u64) -> Vec<u8> {
    let label = id.to_string();
    stdout
        .lines()
        .find_map(|line| line.trim_end().strip_prefix(&label)?.strip_prefix(' '))
        .and_then(|encoded| general_purpose::STANDARD.decode(encoded.trim()).ok())
        .filter(|bytes| is_picture(bytes))
        .unwrap_or_default()
}

/// One little-endian `u32` length and its bytes per requested item, in request
/// order. A length of zero means Android has no picture for that item.
fn frame_thumbnails(stdout: &str, items: &[MediaRef]) -> Vec<u8> {
    let mut framed = Vec::with_capacity(stdout.len());
    for item in items {
        let bytes = thumbnail_of(stdout, item.id);
        let length = u32::try_from(bytes.len()).unwrap_or(0);
        framed.extend_from_slice(&length.to_le_bytes());
        if length > 0 {
            framed.extend_from_slice(&bytes);
        }
    }
    framed
}

fn shell(device: &mut ADBServerDevice, command: &str) -> Result<(String, String), String> {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    device
        .shell_command(&command, Some(&mut stdout), Some(&mut stderr))
        .map_err(|error| format!("Shell command failed: {error}"))?;
    Ok((
        String::from_utf8_lossy(&stdout).into_owned(),
        String::from_utf8_lossy(&stderr).into_owned(),
    ))
}

fn media_index(serial: &str, path: &str) -> Result<Vec<MediaEntry>, String> {
    let Some(folder) = shared_folder(path) else {
        return Ok(Vec::new());
    };
    let mut device = get_adb_device(serial)?;
    let (stdout, stderr) = shell(&mut device, &index_command(&folder))?;
    parse_index(&stdout, &stderr, &folder.path)
}

fn media_thumbnails(serial: &str, path: &str, items: &[MediaRef]) -> Result<Vec<u8>, String> {
    if items.len() > MAX_BATCH {
        return Err(format!(
            "At most {MAX_BATCH} thumbnails can be read at once"
        ));
    }
    let folder = shared_folder(path).ok_or("This folder has no thumbnails on the phone")?;
    if items.is_empty() {
        return Ok(Vec::new());
    }
    let mut device = get_adb_device(serial)?;
    let (stdout, _) = shell(&mut device, &thumbnails_script(folder.user, items))?;
    Ok(frame_thumbnails(&stdout, items))
}

/// The pictures and videos of a shared-storage folder, as Android indexed them.
/// Empty for folders the media store does not cover.
#[tauri::command]
pub async fn adb_media_index(serial: String, path: String) -> Result<Vec<MediaEntry>, String> {
    run_blocking(move || media_index(&serial, &path)).await?
}

/// Small previews for up to 12 indexed files, framed as described on
/// `frame_thumbnails` and returned over binary IPC.
#[tauri::command]
pub async fn adb_media_thumbnails(
    serial: String,
    path: String,
    items: Vec<MediaRef>,
) -> Result<Response, String> {
    let framed = run_blocking(move || media_thumbnails(&serial, &path, &items)).await??;
    Ok(Response::new(framed))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PICTURES: &str = "/storage/emulated/0/Pictures";
    const JPEG: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 1, 2, 3];

    fn image(id: u64) -> MediaRef {
        MediaRef {
            id,
            kind: MediaKind::Image,
        }
    }

    #[test]
    fn shared_storage_aliases_resolve_to_the_indexed_path() {
        for alias in [
            "/sdcard/Pictures/",
            "/storage/self/primary/Pictures",
            PICTURES,
        ] {
            assert_eq!(
                shared_folder(alias),
                Some(SharedFolder {
                    path: PICTURES.to_string(),
                    user: 0
                })
            );
        }
        assert_eq!(shared_folder("/storage/emulated/10/DCIM").unwrap().user, 10);
        assert_eq!(shared_folder("/storage/1A2B-3C4D/DCIM").unwrap().user, 0);
    }

    #[test]
    fn folders_outside_shared_storage_are_not_indexed() {
        for path in [
            "/",
            "/data/local/tmp",
            "/storage",
            "/storage/emulated",
            "/sdcardx",
        ] {
            assert_eq!(shared_folder(path), None, "{path}");
        }
    }

    #[test]
    fn index_command_survives_quotes_in_the_folder_name() {
        let command = index_command(&shared_folder("/sdcard/it's").unwrap());
        assert!(command.contains(r"it'\'''\''s/%"));
        assert!(command.ends_with('\''));
    }

    #[test]
    fn index_rows_keep_commas_and_drop_other_folders() {
        let stdout = format!(
            "Row: 0 _id=38, media_type=1, duration=NULL, width=3000, height=4000, orientation=NULL, _data={PICTURES}/a, b.jpg\r\n\
             Row: 1 _id=55, media_type=3, duration=12430, width=1920, height=1080, orientation=90, _data={PICTURES}/clip.mp4\n\
             Row: 2 _id=56, media_type=1, duration=NULL, width=1, height=1, orientation=0, _data={PICTURES}/deep/c.jpg\n\
             Row: 3 _id=57, media_type=2, duration=9, width=NULL, height=NULL, orientation=NULL, _data={PICTURES}/song.mp3\n"
        );
        let entries = parse_index(&stdout, "", PICTURES).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "a, b.jpg");
        assert_eq!(entries[0].duration_ms, None);
        assert_eq!(entries[1].kind, MediaKind::Video);
        assert_eq!(entries[1].duration_ms, Some(12430));
        assert_eq!(
            (entries[1].width, entries[1].height),
            (Some(1080), Some(1920))
        );
    }

    #[test]
    fn an_empty_folder_is_not_an_error_but_a_refusal_is() {
        assert_eq!(parse_index("No result found.\n", "", PICTURES), Ok(vec![]));
        let refused = parse_index("", "Error while accessing provider:media\n\tat x", PICTURES);
        assert!(refused
            .unwrap_err()
            .ends_with("Error while accessing provider:media"));
    }

    #[test]
    fn missing_thumbnails_are_made_in_parallel_before_any_is_printed() {
        let clip = MediaRef {
            id: 55,
            kind: MediaKind::Video,
        };
        let script = thumbnails_script(0, &[image(42), clip]);
        let wait = script.find("\nwait\n").unwrap();
        assert_eq!(script[..wait].matches(" &").count(), 2);
        assert!(script[..wait].contains("/Pictures/.thumbnails/42.jpg"));
        assert!(script[..wait].contains("content://media/external/video/media/55/thumbnail"));
        assert!(script[wait..].contains("/Movies/.thumbnails/55.jpg"));
        assert!(script.ends_with("rm -rf \"$T\"\n"));
    }

    #[test]
    fn frames_follow_the_request_order_and_mark_missing_pictures() {
        let encoded = general_purpose::STANDARD.encode(JPEG);
        let text = general_purpose::STANDARD.encode("Error: no thumbnail");
        let stdout = format!("4 {text}\n42 {encoded}\n7 \n");
        let framed = frame_thumbnails(&stdout, &[image(7), image(42), image(4), image(99)]);

        let mut expected = 0u32.to_le_bytes().to_vec();
        expected.extend_from_slice(&(JPEG.len() as u32).to_le_bytes());
        expected.extend_from_slice(JPEG);
        expected.extend_from_slice(&0u32.to_le_bytes());
        expected.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(framed, expected);
    }
}
