use crate::window::LeaveDecision;

/// Logs the page's decision about leaving a document or closing the window.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "report_leave_decision")]
pub(crate) fn system_report_leave_decision(decision: LeaveDecision, unsaved: u32) {
  log::info!("Page decided: {} ({unsaved} unsaved)", decision.describe());
}
