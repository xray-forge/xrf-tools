use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::session::{SessionRestore, SessionScope};
use xrf_editor_core::window::InvokingWindow;

use crate::browse::{ArchiveSubject, ArchiveSubjects};

/// What `tool`'s explorer has open in the asking window, the newest it opened, so a reloaded frontend adopts it
/// instead of asking for it again.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "restore_subject")]
pub(crate) async fn archives_restore_subject(
  subjects: State<'_, ArchiveSubjects>,
  window: InvokingWindow,
  tool: String,
) -> TauriResult<SessionRestore<ArchiveSubject>> {
  Ok(subjects.restore(&SessionScope::of(&window, tool)).into())
}
