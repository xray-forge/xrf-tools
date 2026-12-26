use tauri::State;
use xrf_editor_core::session::SessionId;

use crate::browse::ArchiveSubjects;

/// Closes the subjects of `session_ids`, opened or still opening.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "close_subject")]
pub(crate) fn archives_close_subject(subjects: State<'_, ArchiveSubjects>, session_ids: Vec<SessionId>) {
  subjects.close(&session_ids);
}
