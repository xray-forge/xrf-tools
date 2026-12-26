//! Application logging through `xrf-logging`. Backend records and panics go to the console and the run's log file;
//! webview records go only to the run's UI log.

mod editor_log_setup;
mod ui;

pub use editor_log_setup::EditorLogSetup;
pub use ui::{UiLog, UiLogEntry};
