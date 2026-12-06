use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;
use xrf_vfs::XrayRoots;

use crate::browse::VisualBrowses;

/// The roots `tool` browses in the asking window, the newest it opened.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_browse")]
pub(crate) async fn visuals_restore_browse(
  browses: State<'_, VisualBrowses>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<XrayRoots>> {
  Ok(browses.restore(&SessionScope::of(&window, tool)).into())
}
