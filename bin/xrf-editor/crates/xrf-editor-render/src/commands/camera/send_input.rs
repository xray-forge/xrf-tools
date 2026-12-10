use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldInputEvent;

use crate::world::WorldState;

/// Hand a viewport one gesture the page heard over it.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "send_input")]
pub(crate) fn render_send_input(world: State<'_, WorldState>, viewport: RenderViewportId, event: WorldInputEvent) {
  world.lock().send_input(viewport, &event);
}
