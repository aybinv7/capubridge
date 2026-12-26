//! The helper's card on the phone that shows what was just sent, ready to be opened. The files
//! came from the computer, so Android would hide them from the helper: they are made its own.

use crate::commands::files::shell_escape;

const HELPER: &str = "com.capubridge.companion";
const CARD: &str = "com.capubridge.companion/.arrivals.FromCable";
const FOLDER: &str = "/storage/emulated/0/Download";
/// As many as the card lists, see `Arrival.MAX_LISTED` in the helper.
const MAX_LISTED: usize = 50;

/// Who the card says it is from.
pub struct Sender {
    pub computer: String,
    /// Lets the card ask whether this computer may send without debugging too, see
    /// `phone_helper`. `None` while sharing is off here.
    pub introduction: Option<String>,
}

/// What arrived in the phone's Downloads, by the names it has there.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Arrival {
    pub files: Vec<String>,
    pub folders: Vec<String>,
}

impl Arrival {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.folders.is_empty()
    }

    fn listed(&self) -> (&[String], &[String], usize) {
        let folders = &self.folders[..self.folders.len().min(MAX_LISTED)];
        let files = &self.files[..self.files.len().min(MAX_LISTED - folders.len())];
        let more = self.folders.len() + self.files.len() - folders.len() - files.len();
        (files, folders, more)
    }

    /// Opens the card. It does not wait for the files to be handed over.
    pub fn show_command(&self, sender: &Sender) -> String {
        let (files, folders, more) = self.listed();
        let mut command = format!(
            "am start -n {CARD} --es computer {} --es files {} --es folders {} --ei more {more}",
            quoted(&sender.computer),
            quoted(&serde_json::json!(files).to_string()),
            quoted(&serde_json::json!(folders).to_string()),
        );
        if let Some(introduction) = &sender.introduction {
            command.push_str(" --es introduction ");
            command.push_str(&quoted(introduction));
        }
        command
    }

    /// Lets the phone's gallery and other apps know about what came.
    pub fn index_command(&self) -> String {
        let place = match (self.files.as_slice(), self.folders.as_slice()) {
            ([only], []) | ([], [only]) => format!("{FOLDER}/{only}"),
            _ => FOLDER.into(),
        };
        format!(
            "content call --uri content://media --method scan_file --arg {}",
            quoted(&place)
        )
    }

    /// Makes the listed files the helper's own. `None` when there are only folders.
    pub fn hand_over_command(&self) -> Option<String> {
        let (files, _, _) = self.listed();
        if files.is_empty() {
            return None;
        }
        let names: Vec<String> = files
            .iter()
            .map(|name| format!("'{}'", name.replace('\'', "''")))
            .collect();
        let which = format!(
            "relative_path='Download/' AND _display_name IN ({})",
            names.join(",")
        );
        Some(format!(
            "content update --uri content://media/external/file \
             --bind owner_package_name:s:{HELPER} --where {}",
            quoted(&which)
        ))
    }
}

/// `am` reports a missing helper in words and not with an exit code.
pub fn was_shown(answer: &str) -> bool {
    answer.contains("Starting:") && !answer.contains("Error") && !answer.contains("Exception")
}

fn quoted(text: &str) -> String {
    format!("'{}'", shell_escape(text))
}
