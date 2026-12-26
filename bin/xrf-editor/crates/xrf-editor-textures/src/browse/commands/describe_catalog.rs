use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_vfs::XrayRoots;

use crate::browse::TextureMaterialSummary;

/// Reads every descriptor in the roots and summarizes each for the texture tree.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_catalog")]
pub(crate) async fn textures_describe_catalog(
  roots: XrayRoots,
  execution: State<'_, ExecutionState>,
  assets: State<'_, AssetMountState>,
) -> TauriResult<Vec<TextureMaterialSummary>> {
  log::info!("Describing texture descriptors in: {}", roots.describe());

  let assets: AssetMountState = AssetMountState::clone(&assets);

  let summaries: Vec<TextureMaterialSummary> = execution
    .run_blocking("Describing texture descriptors", move || {
      TextureMaterialSummary::sweep_roots(&assets, &roots)
    })
    .await??;

  log::info!("Described {} texture descriptors", summaries.len());

  Ok(summaries)
}
