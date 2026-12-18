use std::sync::Arc;

use tauri::State;
use xrf_editor_core::TauriResult;
use xrf_editor_core::assets::AssetMountState;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::session::{SessionId, SessionSnapshot};

use crate::scene::{SceneObjectDescription, SceneObjectId, SceneObjectsDescription, SceneObjectsPart, SelectedScenes};

/// Describe one object of the open scene's object tools whole, as the inspector shows it: its name, group, flags,
/// transform and what its kind keeps; none where the scene holds no object `id`.
///
/// Call again after a commit that invalidates the scene's objects.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "describe_scene_object")]
pub(crate) async fn levels_describe_scene_object(
  session_id: SessionId,
  id: SceneObjectId,
  scenes: State<'_, SelectedScenes>,
  assets: State<'_, AssetMountState>,
  execution: State<'_, ExecutionState>,
) -> TauriResult<SessionSnapshot<Option<SceneObjectDescription>>> {
  let assets: AssetMountState = AssetMountState::clone(&assets);

  scenes
    .read_on_pool(&execution, session_id, "Describing a scene object", move |current| {
      let objects: Arc<SceneObjectsDescription> =
        SceneObjectsPart::get(current, &assets.search(&current.objects_roots)?);

      Ok(objects.find(&id).cloned())
    })
    .await
}
