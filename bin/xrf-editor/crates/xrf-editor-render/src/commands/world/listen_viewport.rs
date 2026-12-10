use tauri::State;
use xrf_renderer_contract::RenderViewportId;

use crate::world::WorldState;

/// Hear the scene a viewport shows from its camera, the viewport being the focused window's active pane; every other
/// scene plays on silent.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "listen_viewport")]
pub(crate) fn render_listen_viewport(world: State<'_, WorldState>, viewport: RenderViewportId) {
  world.lock().set_listener(viewport);
}
