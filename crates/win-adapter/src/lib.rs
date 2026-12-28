//! Windows implementations of the core ports.
#![cfg(windows)]

pub mod admin;
pub mod backups;
pub mod catalog;
pub mod clipboard;
pub mod hardware;
pub mod nvidia;
pub mod recovery;
pub mod shortcuts;
pub mod utilities;
pub use system::{previous_webview_profile, timestamp};
mod installer;
mod native;
mod office;
mod portable;
mod registry;
mod signature;
mod system;
mod winget;
