use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;

use crate::browse::{TextureBrowses, TextureCatalog};

/// The listing `tool` browses in the asking window, the newest it opened, or null when it holds none.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_browse")]
pub(crate) async fn textures_restore_browse(
  browses: State<'_, TextureBrowses>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<TextureCatalog>> {
  Ok(browses.restore(&SessionScope::of(&window, tool)).into())
}
