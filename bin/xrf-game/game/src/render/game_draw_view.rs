use xrf_game_settings::GameSettings;
use xrf_renderer::{RenderDebugView, RenderOverlay, RenderSelection};

/// Where what the developer's tools draw into the game's view goes: the renderer, which a test stands in for. The view
/// keeps what it was last sent until sent another, so a caller sends only what changed.
pub(crate) trait GameDrawView {
  /// Outlines `selection` in the view from its next frame, or nothing for none.
  fn select(&self, selection: Option<RenderSelection>);

  /// Draws `overlays` over the view from its next frame, in place of those sent before.
  fn draw(&self, overlays: Vec<RenderOverlay>);

  /// Shows the level's own volumes (smart terrains, restrictors, anomalies, level changers) or hides them, from the
  /// next frame, the view drawn as `settings` set it otherwise.
  fn show_volumes(&self, is_shown: bool, settings: &GameSettings);

  /// Shows `view` in place of the picture shown before, from the next frame, the view drawn as `settings` set it
  /// otherwise.
  fn show_debug_view(&self, view: RenderDebugView, settings: &GameSettings);
}
