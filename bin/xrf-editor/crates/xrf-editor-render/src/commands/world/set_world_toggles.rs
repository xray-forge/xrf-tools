use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::WorldToggles;

use crate::world::WorldState;

/// Sets which parts of a viewport's world play: rain, lightning, wind, campfires, ambient effects and spawn groups.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "set_world_toggles")]
pub(crate) fn render_set_world_toggles(
  world: State<'_, WorldState>,
  viewport: RenderViewportId,
  toggles: WorldToggles,
) {
  world.lock().set_toggles(viewport, toggles);
}
