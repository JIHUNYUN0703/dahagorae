//! Pure domain. No clocks, network, process, files, registry, COM, or UI.
#![forbid(unsafe_code)]

/// Shared with the WebView. The package and PE versions remain numeric.
pub const DISPLAY_VERSION: &str = include_str!("../../../assets/display-version.txt").trim_ascii();

pub mod assessment;
pub mod catalog;
pub mod drivers;
pub mod finish;
pub mod hardware;
pub mod privacy;
pub mod quality;
pub mod settings;
pub mod shipping;
pub mod utility;
