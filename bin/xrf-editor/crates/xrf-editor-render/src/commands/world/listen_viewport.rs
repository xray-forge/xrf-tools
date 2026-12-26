use tauri::State;
use xrf_renderer_contract::RenderViewportId;

use crate::world::WorldState;

/// Plays the sound of the scene a viewport shows, heard from its camera; every other scene is silent.
///
/// The page passes the active pane of the focused window.
#[cfg_attr(feature = "typescript-bindings", specta::specta)]
#[tauri::command(rename = "listen_viewport")]
pub(crate) fn render_listen_viewport(world: State<'_, WorldState>, viewport: RenderViewportId) {
  world.lock().set_listener(viewport);
}
