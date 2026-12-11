use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};
use xrf_level_source::LevelSurfacesPart;
use xrf_material::XraySurfaceDescriptor;

use crate::level::{LevelAnswer, SelectedLevels};

/// Describe how the renderer draws each entry of the open level's shader table, in its order, so the page names a
/// surface by the shader id a packed surface carries; resolved again where a commit let it go.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_surfaces")]
pub(crate) async fn levels_describe_surfaces(
  session_id: SessionId,
  levels: State<'_, SelectedLevels>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Arc<Vec<XraySurfaceDescriptor>>>> {
  LevelAnswer::get(
    &levels,
    &assets,
    &execution,
    session_id,
    "Describing the level's surfaces",
    LevelSurfacesPart::get,
  )
  .await
}
