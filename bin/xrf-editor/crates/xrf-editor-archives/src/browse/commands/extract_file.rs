use std::path::PathBuf;
use std::sync::Arc;

use tauri::State;
use xrf_archive_pack::ArchiveExtractResult;
use xrf_editor_core::TauriResult;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::browse::{ArchiveSubject, ArchiveSubjects};

/// Write one file of the open subject to a path the user chose.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "extract_file")]
pub(crate) async fn archives_extract_file(
  session_id: SessionId,
  name: String,
  destination: PathBuf,
  execution: State<'_, ExecutionState>,
  subjects: State<'_, ArchiveSubjects>,
) -> TauriResult<ArchiveExtractResult> {
  log::info!("Extracting file '{name}' to '{}'", destination.display());

  let subject: Arc<SessionSnapshot<ArchiveSubject>> = subjects.require(session_id)?;

  // Off the async worker: the entry is read whole, unpacked where its volume stores it compressed, and written out.
  execution
    .run_blocking("Extracting an archive file", move || {
      subject.extract_file(&name, &destination)
    })
    .await?
}
