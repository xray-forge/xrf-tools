use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldInputEvent;

use crate::world::WorldState;

/// Sends a viewport one input gesture the page received over it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "send_input")]
pub(crate) fn render_send_input(world: State<'_, WorldState>, viewport: RenderViewportId, event: WorldInputEvent) {
  world.lock().send_input(viewport, &event);
}
