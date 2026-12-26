use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::browse::VisualBrowses;

/// Closes the browses of `session_ids`, open or still opening.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_browse")]
pub(crate) fn visuals_close_browse(browses: State<'_, VisualBrowses>, session_ids: Vec<SessionId>) {
  browses.close(&session_ids);
}
