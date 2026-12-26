use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_vfs::XrayRoots;

use crate::browse::VisualBrowses;

/// Opens a browse of the given roots, under a session independent of the opened models.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "open_browse")]
pub(crate) async fn visuals_open_browse(
  session_id: SessionId,
  roots: XrayRoots,
  browses: State<'_, VisualBrowses>,
) -> TauriResult<Arc<SessionSnapshot<XrayRoots>>> {
  browses.begin_open(session_id)?.commit(roots)
}
