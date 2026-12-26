use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_dds::DdsMipmaps;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobStart};
use xrf_editor_core::session::SessionSnapshot;
use xrf_job::JobProgress;

use crate::encoding::{TextureDocument, TextureDocuments, TextureEncodingComparison, TexturesCompareRequest};
use crate::ipc::textures::TEXTURES_JOB_COMPARE_ENCODINGS;
use crate::lease::TEXTURE_ENCODE_GROUP;

/// Encodes a document's texture in every candidate format, compares each with the original, and keeps the encodes.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "compare_encodings")]
pub(crate) async fn textures_compare_encodings(
  request: TexturesCompareRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
  documents: State<'_, TextureDocuments>,
  assets: State<'_, AssetMountState>,
  registry: State<'_, Arc<JobRegistry>>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<TextureEncodingComparison> {
  // Both refusals come before the job starts, so a refused comparison never shows as a failed job.
  let mipmaps: DdsMipmaps = request.to_mipmaps()?;
  let document: Arc<SessionSnapshot<TextureDocument>> = documents.require(request.document_id)?;

  log::info!("Comparing encodings of texture: {}", document.label);

  let start: JobStart = JobStart::new(job_id, TEXTURES_JOB_COMPARE_ENCODINGS)
    .with_request(&request)
    .with_exclusion_group(TEXTURE_ENCODE_GROUP)
    .with_progress(progress);
  let assets: AssetMountState = AssetMountState::clone(&assets);

  registry
    .run(
      &execution,
      start,
      move |job| -> TauriResult<TextureEncodingComparison> {
        // Candidates finished before a cancellation stay usable while the document is open.
        let answer: TextureEncodingComparison = document.weigh(&job, &request, mipmaps, &assets)?;

        log::info!(
          "Compared {} encodings of '{}'",
          answer.candidates.len(),
          answer.reference
        );

        Ok(answer)
      },
      |comparison| comparison.outcome,
    )
    .await
}
