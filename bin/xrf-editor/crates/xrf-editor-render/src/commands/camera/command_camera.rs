use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldCameraCommand;

use crate::world::WorldState;

/// Ask a viewport's camera to reset or dolly.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "command_camera")]
pub(crate) fn render_command_camera(
  world: State<'_, WorldState>,
  viewport: RenderViewportId,
  command: WorldCameraCommand,
) {
  world.lock().command_camera(viewport, command);
}
