use tauri::State;
use xrf_editor_core::window::{InvokingWindow, WindowCloseApprovals};

/// Approves the next close of the invoking window, once its page has agreed to it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "approve_window_close")]
pub(crate) fn system_approve_window_close(approvals: State<'_, WindowCloseApprovals>, window: InvokingWindow) {
  let label: &str = window.get_label();

  log::info!("Window '{label}' may close: its page agreed");

  approvals.approve(label);
}
