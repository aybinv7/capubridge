//! Receives files, pictures and text from a phone on the same network, with USB and wireless
//! debugging off. Speaks the LocalSend protocol over TLS to Capubridge's Android helper.

mod app_desk;
pub mod commands;
mod conclude;
mod config;
mod desk;
mod discovery;
mod file_names;
mod identity;
mod incoming_file;
mod listener;
mod phones;
mod pictures;
mod pinned;
mod receiver;
mod registry;
mod routes;
mod service;
mod tls;
mod transfer;
mod wire;

#[cfg(test)]
mod tests;

pub use config::KnownPhone;
pub use identity::ShareIdentity;
pub use phones::MetPhone;
pub use pinned::client_config;
pub use service::{computer_name, NearbyShare};
#[cfg(test)]
pub use tls::server_config;
#[cfg(test)]
pub use wire::UploadQuery;
pub use wire::{
    DeviceInfo, OfferedFile, PrepareRequest, PrepareResponse, INFO_PATH, PREPARE_PATH, UPLOAD_PATH,
};
