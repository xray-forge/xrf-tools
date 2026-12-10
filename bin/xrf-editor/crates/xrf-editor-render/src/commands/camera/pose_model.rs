use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldModelPose;

use crate::world::WorldState;

/// Stand one viewport's skinned models in a pose.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "pose_model")]
pub(crate) fn render_pose_model(world: State<'_, WorldState>, viewport: RenderViewportId, pose: WorldModelPose) {
  world.lock().pose_model(viewport, &pose);
}
