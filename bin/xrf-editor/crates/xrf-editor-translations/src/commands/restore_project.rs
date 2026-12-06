use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;
use xrf_translation::TranslationProjectDescriptor;

use crate::project::TranslationProjects;

/// The translations project `tool` holds in the asking window, the newest it opened, for a page attaching to it after a
/// reload.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_project")]
pub(crate) async fn translations_restore_project(
  projects: State<'_, TranslationProjects>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<TranslationProjectDescriptor>> {
  Ok(projects.restore(&SessionScope::of(&window, tool)).into())
}
