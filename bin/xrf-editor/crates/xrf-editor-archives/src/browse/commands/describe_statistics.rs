use tauri::State;
use xrf_archive_stats::ArchiveStatistics;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::browse::ArchiveSubjects;

/// Breaks down the open subject by extension, directory, size and source.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_statistics")]
pub(crate) async fn archives_describe_statistics(
  session_id: SessionId,
  execution: State<'_, ExecutionState>,
  subjects: State<'_, ArchiveSubjects>,
) -> TauriResult<SessionSnapshot<ArchiveStatistics>> {
  log::info!("Describing archive statistics");

  // On the pool, because the pass covers every entry of an installation.
  let statistics: SessionSnapshot<ArchiveStatistics> = subjects
    .read_on_pool(&execution, session_id, "Describing the archive statistics", |subject| {
      Ok(subject.describe_statistics())
    })
    .await?;

  log::info!(
    "Described {} files across {} extensions",
    statistics.overview.total.files,
    statistics.extensions.len()
  );

  Ok(statistics)
}
