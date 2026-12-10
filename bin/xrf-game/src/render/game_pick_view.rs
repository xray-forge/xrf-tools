use std::sync::mpsc::Receiver;

use xrf_error::XrfResult;
use xrf_game_developer::DeveloperViewClick;
use xrf_renderer_contract::RenderPick;

/// Picker for points in the game view: the renderer, or a test double. Asking never waits; the answer arrives after the
/// next drawn frame, and never for a view the renderer does not draw.
pub(crate) trait GamePickView {
  /// Asks what the view draws under `at`.
  fn pick(&self, at: DeveloperViewClick) -> Receiver<XrfResult<RenderPick>>;
}
