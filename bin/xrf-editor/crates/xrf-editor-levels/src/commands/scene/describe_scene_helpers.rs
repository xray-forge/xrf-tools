use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::scene::{SceneHelpersDescription, SceneHelpersPart, SelectedScenes};

/// Describe the open scene's helpers: their extent, to frame a camera on a scene drawing only them, how many each
/// helped tool draws, and which spawn points draw as their models.
///
/// Call again after a commit that invalidates them.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_scene_helpers")]
pub(crate) async fn levels_describe_scene_helpers(
  session_id: SessionId,
  scenes: State<'_, SelectedScenes>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Arc<SceneHelpersDescription>>> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  scenes
    .read_on_pool(
      &execution,
      session_id,
      "Describing the scene's helpers",
      move |current| {
        Ok(Arc::clone(
          &SceneHelpersPart::get(current, &assets.search(&current.game.roots)?).description,
        ))
      },
    )
    .await
}
