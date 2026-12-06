use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobStart};
use xrf_editor_render::TextureReloads;
use xrf_job::JobProgress;
use xrf_texture::{BuildTextureOptions, ImageFileReader};
use xrf_thm::ThmFile;
use xrf_utils::error_to_string;

use crate::edit::{TextureBuildOutcome, TexturesBuildRequest};
use crate::ipc::textures::TEXTURES_JOB_BUILD;
use crate::lease::TEXTURE_ENCODE_GROUP;

/// Rebuild a texture from a source image, the way its descriptor says to.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "build_from_source")]
pub(crate) async fn textures_build_from_source(
  request: TexturesBuildRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
  registry: State<'_, Arc<JobRegistry>>,
  execution: State<'_, ExecutionState>,
  reloads: State<'_, TextureReloads>,
  assets: State<'_, AssetMountState>,
) -> TauriResult<TextureBuildOutcome> {
  let assets: AssetMountState = assets.inner().clone();
  let start: JobStart = JobStart::new(job_id, TEXTURES_JOB_BUILD)
    .with_request(&request)
    .with_exclusion_group(TEXTURE_ENCODE_GROUP)
    .with_resources(request.to_resources())
    .with_progress(progress);

  log::info!("Building texture {} from {}", request.destination, request.source);

  let outcome: TextureBuildOutcome = registry
    .run(
      &execution,
      start,
      move |job| {
        let options: BuildTextureOptions = BuildTextureOptions {
          destination: request.to_destination(),
          source: ImageFileReader::read_rgba(&request.source).map_err(error_to_string)?,
          descriptor: request.descriptor.to_descriptor(Some(ThmFile::new_texture())),
          normal_map: request.to_normal_map()?,
          quality: request.quality.to_quality(),
        };

        TextureBuildOutcome::build(&job, &options, &assets)
      },
      |outcome| outcome.outcome,
    )
    .await?;

  // A file outside every watched root is drawn as written only once asked for; the watcher reloads the rest.
  let written: Vec<&String> = std::iter::once(&outcome.destination)
    .chain(outcome.companion.as_ref())
    .collect();

  reloads.reload_written(&written);

  Ok(outcome)
}
