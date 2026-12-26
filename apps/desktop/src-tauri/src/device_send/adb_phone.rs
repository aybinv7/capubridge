//! The phone's Downloads folder, reached over ADB.

use std::io::Read;

use adb_client::server_device::ADBServerDevice;
use adb_client::ADBDeviceExt;

use super::arrival_card::{was_shown, Arrival, Sender};
use super::send::PhoneFolder;
use crate::commands::adb::get_adb_device;
use crate::commands::files::shell_escape;

const DOWNLOADS: &str = "/sdcard/Download";

pub struct AdbPhone {
    device: ADBServerDevice,
}

impl AdbPhone {
    pub fn connect(serial: &str) -> Result<Self, String> {
        Ok(Self {
            device: get_adb_device(serial)?,
        })
    }

    pub fn shell(&mut self, command: &str) -> Result<String, String> {
        let mut output = Vec::new();
        self.device
            .shell_command(&command, Some(&mut output), None)
            .map_err(|error| error.to_string())?;
        Ok(String::from_utf8_lossy(&output).into_owned())
    }

    /// Opens the helper's card about what arrived. `false` when the phone has no such helper.
    pub fn show(&mut self, arrival: &Arrival, sender: &Sender) -> bool {
        match self.shell(&format!("{} 2>&1", arrival.show_command(sender))) {
            Ok(answer) => was_shown(&answer),
            Err(error) => {
                log::warn!("[device-send] the arrival was not shown: {error}");
                false
            }
        }
    }

    /// Makes what arrived visible to other apps, and to the helper so that its card can open it.
    pub fn hand_over(&mut self, arrival: &Arrival, to_helper: bool) -> Result<(), String> {
        self.shell(&arrival.index_command())?;
        if let Some(command) = arrival.hand_over_command().filter(|_| to_helper) {
            self.shell(&command)?;
        }
        Ok(())
    }
}

impl PhoneFolder for AdbPhone {
    fn names(&mut self) -> Result<Vec<String>, String> {
        let listing = self.shell(&format!("ls -1a {DOWNLOADS} 2>/dev/null"))?;
        Ok(listing
            .lines()
            .map(|line| line.trim_end_matches('\r').to_string())
            .collect())
    }

    fn put(&mut self, source: &mut dyn Read, path: &str) -> Result<(), String> {
        self.device
            .push(source, format!("{DOWNLOADS}/{path}"))
            .map_err(|error| error.to_string())
    }

    fn discard(&mut self, path: &str) {
        let command = format!("rm -f '{DOWNLOADS}/{}'", shell_escape(path));
        if let Err(error) = self.shell(&command) {
            log::warn!("[device-send] a partial file may be left on the phone: {error}");
        }
    }
}
