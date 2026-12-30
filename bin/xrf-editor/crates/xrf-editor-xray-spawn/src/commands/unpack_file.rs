use std::sync::Arc;

use tauri::State;
use tauri::ipc::Channel;
use uuid::Uuid;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::jobs::JobRegistry;
use xrf_job::JobProgress;

use crate::conversion::{SpawnConversion, SpawnConversionResult};
use crate::request::SpawnConvertRequest;

/// Unpacks a spawn file into a directory of chunks as a job, on the lane shared with packing. Refuses an existing
/// directory unless forced.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "unpack_file")]
pub(crate) async fn xray_spawn_unpack_file(
  execution: State<'_, ExecutionState>,
  registry: State<'_, Arc<JobRegistry>>,
  assets: State<'_, AssetMountState>,
  request: SpawnConvertRequest,
  job_id: Uuid,
  progress: Channel<JobProgress>,
) -> TauriResult<SpawnConversionResult> {
  SpawnConversion::Unpack
    .run(&execution, &registry, &assets, request, job_id, progress)
    .await
}
