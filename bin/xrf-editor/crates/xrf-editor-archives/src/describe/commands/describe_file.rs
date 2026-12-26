use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::browse::ArchiveSubjects;
use crate::describe::ArchiveFileDescription;

/// Describes one entry of the open subject as text, for a format the viewer cannot draw.
///
/// It runs on the pool, because a describer may parse a whole level bundle or seek through a large file.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_file")]
pub(crate) async fn archives_describe_file(
  session_id: SessionId,
  name: String,
  execution: State<'_, ExecutionState>,
  subjects: State<'_, ArchiveSubjects>,
) -> TauriResult<SessionSnapshot<ArchiveFileDescription>> {
  log::info!("Describing file: {name}");

  subjects
    .read_on_pool(&execution, session_id, "Describing an archive entry", move |subject| {
      subject.describe_file(&name)
    })
    .await
}
