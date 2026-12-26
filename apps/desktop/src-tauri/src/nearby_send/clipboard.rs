//! What was last copied on this computer, in a form that can be sent.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use arboard::{Clipboard, Error};
use image::{ImageFormat, RgbaImage};
use serde::Serialize;

const FOLDER: &str = "capubridge-copied";
const PICTURE_NAME: &str = "Copied picture.png";
const KEPT_FOR: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Copied {
    Text { text: String },
    Files { paths: Vec<PathBuf> },
    Nothing,
}

/// Text comes before a picture: spreadsheets put both there, and the text is what was meant.
pub fn copied() -> Result<Copied, String> {
    let mut clipboard = Clipboard::new().map_err(|e| e.to_string())?;
    if let Some(paths) = found(clipboard.get().file_list())?.filter(|paths| !paths.is_empty()) {
        return Ok(Copied::Files { paths });
    }
    if let Some(text) = found(clipboard.get_text())?.filter(|text| !text.trim().is_empty()) {
        return Ok(Copied::Text { text });
    }
    let Some(picture) = found(clipboard.get_image())? else {
        return Ok(Copied::Nothing);
    };
    let pixels = RgbaImage::from_raw(
        picture.width as u32,
        picture.height as u32,
        picture.bytes.into_owned(),
    )
    .ok_or("The copied picture is damaged")?;
    let path = keep_picture(&std::env::temp_dir().join(FOLDER), &pixels)?;
    Ok(Copied::Files { paths: vec![path] })
}

fn found<T>(content: Result<T, Error>) -> Result<Option<T>, String> {
    match content {
        Ok(content) => Ok(Some(content)),
        Err(Error::ContentNotAvailable | Error::ConversionFailure) => Ok(None),
        Err(error) => Err(error.to_string()),
    }
}

/// Each picture gets a folder of its own, as an earlier one may still wait to be sent.
pub(super) fn keep_picture(folder: &Path, pixels: &RgbaImage) -> Result<PathBuf, String> {
    let failed = |error: std::io::Error| format!("The copied picture was not saved: {error}");
    fs::create_dir_all(folder).map_err(failed)?;
    forget_old(folder);
    let own = folder.join(uuid::Uuid::new_v4().to_string());
    fs::create_dir(&own).map_err(failed)?;
    let path = own.join(PICTURE_NAME);
    pixels
        .save_with_format(&path, ImageFormat::Png)
        .map_err(|error| format!("The copied picture was not saved: {error}"))?;
    Ok(path)
}

fn forget_old(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    let now = SystemTime::now();
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|details| details.modified())
            .is_ok_and(|made| now.duration_since(made).is_ok_and(|age| age > KEPT_FOR));
        if old {
            if let Err(error) = fs::remove_dir_all(entry.path()) {
                log::debug!("[nearby-send] an old copied picture stayed: {error}");
            }
        }
    }
}
