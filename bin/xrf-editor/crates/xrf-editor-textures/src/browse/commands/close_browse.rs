use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::browse::TextureBrowses;

/// Closes the browses in `session_ids`, open or still opening.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_browse")]
pub(crate) fn textures_close_browse(browses: State<'_, TextureBrowses>, session_ids: Vec<SessionId>) {
  browses.close(&session_ids);
}
