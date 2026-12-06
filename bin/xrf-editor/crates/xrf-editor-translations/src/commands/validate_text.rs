use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::SessionId;
use xrf_utils::error_to_string;

use crate::project::TranslationProjects;

/// Report why a language cannot hold a value — a character its code page lacks, or a text too long for the game to
/// load — or nothing when the value is writable.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "validate_text")]
pub(crate) async fn translations_validate_text(
  session_id: SessionId,
  language: &str,
  text: &str,
  projects: State<'_, TranslationProjects>,
) -> TauriResult<Option<String>> {
  let project = projects.require(session_id)?;

  project.find_unwritable(language, text).map_err(error_to_string)
}
