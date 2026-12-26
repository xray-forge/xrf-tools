use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::SessionId;

use crate::project::TranslationProjects;

/// Returns why a language cannot hold a value, or null when it can.
///
/// A character may be missing from the language's code page, or the text may be too long for the game to load.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "validate_text")]
pub(crate) async fn translations_validate_text(
  session_id: SessionId,
  language: &str,
  text: &str,
  projects: State<'_, TranslationProjects>,
) -> TauriResult<Option<String>> {
  let project = projects.require(session_id)?;

  project.find_unwritable(language, text).map_err(String::from)
}
