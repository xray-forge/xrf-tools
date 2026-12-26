use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldCamera;

use crate::world::WorldState;

/// Sets a viewport's camera; setting the same start again keeps the position the camera has moved to.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_camera")]
pub(crate) fn render_set_camera(world: State<'_, WorldState>, viewport: RenderViewportId, camera: WorldCamera) {
  world.lock().set_camera(viewport, camera);
}
