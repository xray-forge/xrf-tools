use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::logging::UiLog;

use crate::ui_log::{UiLogBatch, UiLogRecord};

/// Writes a batch of webview records to this run's UI log, in order, filtering each by the backend's rules. A batch of
/// more than 512 records is refused whole.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "write_ui_log")]
pub(crate) async fn system_write_ui_log(log: State<'_, UiLog>, records: Vec<UiLogRecord>) -> TauriResult {
  // Asynchronous, so the writes run off the thread that handles the window's events.
  UiLogBatch::new(records)?.write_to(&log)
}
