//! Copies files from this computer into the phone's Downloads folder over ADB, so it works the
//! same by cable and by wireless debugging. `nearby_send` does it for phones without debugging.

mod adb_phone;
mod arrival_card;
pub mod commands;
mod metered;
mod phone_names;
mod plan;
mod send;
mod sends;

#[cfg(test)]
mod tests;

pub use adb_phone::AdbPhone;
#[cfg(test)]
pub use arrival_card::Sender;
pub use phone_names::FreeNames;
pub use plan::{name_of, plan, Plan, PlannedFile};
#[cfg(test)]
pub use send::send;
pub use send::{Progress, SendReport};
pub use sends::{DeviceSends, Teller};
