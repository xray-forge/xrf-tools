use xrf_game_settings::GameSettings;
use xrf_renderer_contract::{RenderDebugView, RenderOverlay, RenderSelection};

/// View that shows the developer tools' drawing: the renderer, or a test double.
///
/// It keeps what it was last sent, so callers send only changes.
pub trait GameDrawView {
  /// Outlines `selection` from the next frame, or clears the outline for `None`.
  fn select(&self, selection: Option<RenderSelection>);

  /// Draws `overlays` over the view from the next frame, replacing the previous ones.
  fn draw(&self, overlays: Vec<RenderOverlay>);

  /// Shows or hides the level's volumes (smart terrains, restrictors, anomalies, level changers) from the next frame.
  ///
  /// `settings` control the rest of the picture.
  fn show_volumes(&self, is_shown: bool, settings: &GameSettings);

  /// Shows the debug view `view` in place of the normal picture from the next frame, with `settings` for the rest.
  fn show_debug_view(&self, view: RenderDebugView, settings: &GameSettings);

  /// Drops the renderer's GPU on purpose, after which it starts again.
  fn lose_gpu(&self);
}
