use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;
use xrf_translation::TranslationProjectDescriptor;

use crate::project::TranslationProjects;

/// Returns the newest translation project `tool` opened in the calling window, for a page that reloaded.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_project")]
pub(crate) async fn translations_restore_project(
  projects: State<'_, TranslationProjects>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<TranslationProjectDescriptor>> {
  Ok(projects.restore(&SessionScope::of(&window, tool)).into())
}
