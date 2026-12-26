use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::browse::{ArchiveOverrideReport, ArchiveSubjects};

/// Lists the engine paths the open subject holds in several copies, and the copies no lookup reaches.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_overrides")]
pub(crate) async fn archives_list_overrides(
  session_id: SessionId,
  execution: State<'_, ExecutionState>,
  subjects: State<'_, ArchiveSubjects>,
) -> TauriResult<SessionSnapshot<ArchiveOverrideReport>> {
  log::info!("Describing archive overrides");

  let report: SessionSnapshot<ArchiveOverrideReport> = subjects
    .read_on_pool(&execution, session_id, "Describing the archive overrides", |subject| {
      Ok(subject.describe_overrides())
    })
    .await?;

  log::info!(
    "Described {} overridden and {} unreachable entries",
    report.overridden.len(),
    report.unreachable.len()
  );

  Ok(report)
}
