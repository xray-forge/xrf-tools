use tauri::State;
use xrf_archive::ArchiveReadResult;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::browse::ArchiveSubjects;

/// Read one file of the open subject as text, subject to the viewer's read policy, whose ceiling keeps it a short read.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "read_file")]
pub(crate) async fn archives_read_file(
  session_id: SessionId,
  name: String,
  execution: State<'_, ExecutionState>,
  subjects: State<'_, ArchiveSubjects>,
) -> TauriResult<SessionSnapshot<ArchiveReadResult>> {
  log::info!("Reading file: {name}");

  subjects
    .read_on_pool(&execution, session_id, "Reading an archive file", move |subject| {
      subject.read_text(&name)
    })
    .await
}
