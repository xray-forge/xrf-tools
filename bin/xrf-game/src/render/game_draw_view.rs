use xrf_game_settings::GameSettings;
use xrf_renderer_contract::{RenderDebugView, RenderOverlay, RenderSelection};

/// Target for developer tool drawing in the game view: the renderer, or a test double. The view keeps what it was last
/// sent, so callers send only changes.
pub(crate) trait GameDrawView {
  /// Outlines `selection` from the next frame, or clears the outline for `None`.
  fn select(&self, selection: Option<RenderSelection>);

  /// Draws `overlays` over the view from the next frame, replacing those sent before.
  fn draw(&self, overlays: Vec<RenderOverlay>);

  /// Shows or hides the level volumes (smart terrains, restrictors, anomalies, level changers) from the next frame,
  /// drawing the rest as `settings` say.
  fn show_volumes(&self, is_shown: bool, settings: &GameSettings);

  /// Shows `view` instead of the previous picture from the next frame, drawing the rest as `settings` say.
  fn show_debug_view(&self, view: RenderDebugView, settings: &GameSettings);
}
