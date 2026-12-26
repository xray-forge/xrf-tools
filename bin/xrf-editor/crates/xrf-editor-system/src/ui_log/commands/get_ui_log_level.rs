use tauri::State;
use xrf_editor_core::logging::UiLog;

use crate::ui_log::UiLogLevel;

/// Returns the most verbose level at which any webview record can be written, or null when none is.
///
/// The page drops records below it before sending. The backend filters each received record again by its scope.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "get_ui_log_level")]
pub(crate) fn system_get_ui_log_level(log: State<'_, UiLog>) -> Option<UiLogLevel> {
  log.get_level().map(UiLogLevel::from)
}
