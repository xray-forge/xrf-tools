use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_dds::DdsMipFilter;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::{JobRegistry, JobStart};
use xrf_editor_render::TextureReloads;
use xrf_job::JobProgress;
use xrf_texture::{GenerateBumpProcessor, GenerateBumpResult};

use crate::edit::{TextureMakeBumpOutcome, TextureStagedWriter, TexturesMakeBumpRequest};
use crate::ipc::textures::TEXTURES_JOB_MAKE_BUMP;
use crate::lease::TEXTURE_ENCODE_GROUP;

/// Generates the `_bump` and `_bump#` pair of a texture from a height map.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "make_bump")]
pub(crate) async fn textures_make_bump(
  request: TexturesMakeBumpRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
  registry: State<'_, Arc<JobRegistry>>,
  execution: State<'_, ExecutionState>,
  reloads: State<'_, TextureReloads>,
  assets: State<'_, AssetMountState>,
) -> TauriResult<TextureMakeBumpOutcome> {
  log::info!("Generating bump pair for: {}", request.destination);

  let assets: AssetMountState = assets.inner().clone();
  let mip_filter: DdsMipFilter = request.to_mip_filter()?;
  let start: JobStart = JobStart::new(job_id, TEXTURES_JOB_MAKE_BUMP)
    .with_request(&request)
    .with_exclusion_group(TEXTURE_ENCODE_GROUP)
    .with_resources(request.to_resources())
    .with_progress(progress);

  let outcome: TextureMakeBumpOutcome = registry
    .run(
      &execution,
      start,
      move |job| {
        let mut writer: TextureStagedWriter = TextureStagedWriter::default();
        let result: GenerateBumpResult =
          GenerateBumpProcessor::generate_into(&request.to_options(job, mip_filter)?, &mut writer)?;

        // Publishes both halves as one write; a cancelled run staged neither.
        writer.publish(&assets)?;

        TauriResult::Ok(TextureMakeBumpOutcome::of(&result))
      },
      |outcome| outcome.outcome,
    )
    .await?;

  // The watcher reloads files in watched roots; a file outside them is reloaded only on request.
  reloads.reload_written(&[&outcome.bump, &outcome.companion]);

  Ok(outcome)
}
