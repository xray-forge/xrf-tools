use tauri::State;
use xrf_renderer_contract::RenderViewportId;

use crate::world::WorldState;

/// Plays a weather ambient effect near a viewport's camera at once, ending the current one; none plays indoors.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "play_ambient_effect")]
pub(crate) fn render_play_ambient_effect(world: State<'_, WorldState>, viewport: RenderViewportId) {
  world.lock().play_ambient_effect(viewport);
}
