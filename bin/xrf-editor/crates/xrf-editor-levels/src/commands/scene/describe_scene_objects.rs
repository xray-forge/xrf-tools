use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::scene::{SceneObjectsDescription, SceneObjectsOutline, SceneObjectsPart, SelectedScenes};

/// Lists the objects of the open scene's object tools for the outliner; `describe_scene_object` describes one with all
/// its properties.
///
/// Call again after a commit that invalidates them.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_scene_objects")]
pub(crate) async fn levels_describe_scene_objects(
  session_id: SessionId,
  scenes: State<'_, SelectedScenes>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<SceneObjectsOutline>> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  scenes
    .read_on_pool(
      &execution,
      session_id,
      "Outlining the scene's objects",
      move |current| {
        let objects: Arc<SceneObjectsDescription> =
          SceneObjectsPart::get(current, &assets.search(&current.objects_roots)?);

        Ok(SceneObjectsOutline::from(objects.as_ref()))
      },
    )
    .await
}
