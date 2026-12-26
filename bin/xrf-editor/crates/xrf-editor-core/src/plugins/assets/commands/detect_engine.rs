use tauri::State;
use xrf_engine_target::XrayEngineResolution;
use xrf_vfs::XrayRoots;

use crate::assets::AssetMountState;
use crate::execution::ExecutionState;
use crate::tauri_result::TauriResult;

/// Detects the engine the roots target, as an open with automatic detection does.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "detect_engine")]
pub(crate) async fn assets_detect_engine(
  roots: XrayRoots,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<XrayEngineResolution> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Detecting the engine", move || {
      let resolution: XrayEngineResolution = assets.detect_engine(&roots);

      log::info!("Detected roots {} as {}", roots.describe(), resolution.describe());

      resolution
    })
    .await
}
