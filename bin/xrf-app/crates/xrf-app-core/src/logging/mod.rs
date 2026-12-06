//! Application logging through `xrf-logging`: backend records go to the console and the run's log file, panics
//! included; webview records go only to the run's UI log.

mod app_log_setup;
mod ui;

pub use app_log_setup::AppLogSetup;
pub use ui::{UiLog, UiLogEntry};
