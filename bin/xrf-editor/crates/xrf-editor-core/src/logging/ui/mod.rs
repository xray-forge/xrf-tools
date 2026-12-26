//! UI log of the run: webview records, filtered by the backend's rules and written only to the UI log file.

mod ui_log;
mod ui_log_entry;
mod ui_log_filter;
mod ui_log_writer;

#[cfg(test)]
mod tests;

pub use ui_log::UiLog;
pub use ui_log_entry::UiLogEntry;
