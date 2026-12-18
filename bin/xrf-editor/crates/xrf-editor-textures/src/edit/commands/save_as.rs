use std::path::Path;
use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobResource, JobStart};
use xrf_editor_core::session::SessionSnapshot;
use xrf_editor_render::TextureReloads;
use xrf_job::JobProgress;

use crate::edit::{TextureSaveAsOutcome, TextureSaveAsWriter, TextureWrite, TexturesSaveAsRequest};
use crate::encoding::{TextureDocument, TextureDocuments};
use crate::ipc::textures::TEXTURES_JOB_SAVE_AS;

/// Save a texture, as edited, under a new name: its texture, descriptor and bump pair, the texture holding what was
/// changed of it. The original is not changed.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "save_as")]
#[expect(
  clippy::too_many_arguments,
  reason = "Tauri injects each managed state as an argument of its own"
)]
pub(crate) async fn textures_save_as(
  request: TexturesSaveAsRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
  documents: State<'_, TextureDocuments>,
  assets: State<'_, AssetMountState>,
  registry: State<'_, Arc<JobRegistry>>,
  execution: State<'_, ExecutionState>,
  reloads: State<'_, TextureReloads>,
) -> TauriResult<TextureSaveAsOutcome> {
  log::info!(
    "Saving texture {} as {}",
    request.target.reference,
    request.target.destination
  );

  let document: Option<Arc<SessionSnapshot<TextureDocument>>> = request
    .texture
    .as_ref()
    .map(|save| documents.require(save.document_id))
    .transpose()?;

  // Checked before the job starts, so pixels of another texture are refused without a failed job.
  if let Some(document) = &document {
    document.require_paired(Path::new(&request.sources.descriptor.path))?;
  }

  // Where the copy's files land is decided by the commit, so the job claims the original's files.
  let start: JobStart = JobStart::new(job_id, TEXTURES_JOB_SAVE_AS)
    .with_request(&request)
    .with_resources(vec![
      JobResource::file(&request.sources.texture.path),
      JobResource::file(&request.sources.descriptor.path),
    ])
    .with_progress(progress);
  let assets: AssetMountState = AssetMountState::clone(&assets);

  let outcome: TextureSaveAsOutcome = registry
    .run(
      &execution,
      start,
      move |job| {
        let texture: Option<TextureWrite> = match (&request.texture, document) {
          (Some(save), Some(document)) => Some(document.require_write(save, request.form.has_alpha())?),
          _ => None,
        };

        TextureSaveAsWriter::write(&assets, &job, &request, texture)
      },
      |outcome| outcome.outcome,
    )
    .await?;

  // Any viewport already showing one of the copy's names reloads it.
  reloads.reload_written(&outcome.written);

  Ok(outcome)
}
