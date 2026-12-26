use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;

use crate::browse::{ArchiveSubject, ArchiveSubjects};

/// Returns the newest subject `tool` opened in the calling window, so a reloaded page can attach to it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_subject")]
pub(crate) async fn archives_restore_subject(
  subjects: State<'_, ArchiveSubjects>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<ArchiveSubject>> {
  Ok(subjects.restore(&SessionScope::of(&window, tool)).into())
}
