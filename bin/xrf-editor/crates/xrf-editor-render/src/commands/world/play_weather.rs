use tauri::State;
use xrf_renderer_contract::RenderViewportId;
use xrf_world::{WorldWeatherPlay, WorldWeatherTransition};

use crate::world::WorldState;

/// Plays a weather in a viewport's level: a cycle by name, a keyframe set by hand, or none.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "play_weather")]
pub(crate) fn render_play_weather(
  world: State<'_, WorldState>,
  viewport: RenderViewportId,
  play: WorldWeatherPlay,
  transition: WorldWeatherTransition,
) {
  world.lock().play_weather(viewport, play, transition);
}
