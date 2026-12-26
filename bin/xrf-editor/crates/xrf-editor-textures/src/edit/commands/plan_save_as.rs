use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;

use crate::edit::{TextureSaveAsPlan, TexturesPlanSaveAsRequest};

/// Returns the files and renames a Save as would write, without writing anything.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "plan_save_as")]
pub(crate) async fn textures_plan_save_as(
  request: TexturesPlanSaveAsRequest,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<TextureSaveAsPlan> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  execution
    .run_blocking("Planning a texture Save as", move || {
      TextureSaveAsPlan::build(
        &assets.search(&request.target.roots)?,
        &request.target,
        &request.form,
        request.bump,
      )
    })
    .await?
}
