use tauri::State;
use xrf_archive::{ArchiveProject, ArchiveSharedPayload};
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::browse::ArchiveSubjects;

/// Lists the payloads that several entries of the open volume set share.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "list_shared_payloads")]
pub(crate) async fn archives_list_shared_payloads(
  session_id: SessionId,
  execution: State<'_, ExecutionState>,
  subjects: State<'_, ArchiveSubjects>,
) -> TauriResult<SessionSnapshot<Vec<ArchiveSharedPayload>>> {
  log::info!("Listing archive shared payloads");

  // On the pool, because the pass covers the whole name table of an installation.
  let payloads: SessionSnapshot<Vec<ArchiveSharedPayload>> = subjects
    .read_on_pool(
      &execution,
      session_id,
      "Listing the archive shared payloads",
      |subject| subject.require_volumes().map(ArchiveProject::list_shared_payloads),
    )
    .await?;

  log::info!("Listed {} shared archive payloads", payloads.len());

  Ok(payloads)
}
