use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldCamera;

use crate::world::WorldState;

/// Describe a viewport's camera; described again from the same start, it keeps where it has been moved.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_camera")]
pub(crate) fn render_set_camera(world: State<'_, WorldState>, viewport: RenderViewportId, camera: WorldCamera) {
  world.lock().set_camera(viewport, camera);
}
