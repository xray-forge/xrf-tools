use std::sync::mpsc::Receiver;

use xrf_error::XrfResult;
use xrf_game_developer::DeveloperViewClick;
use xrf_renderer::RenderPick;

/// Where a point of the game's view is picked: the renderer, which a test stands in for. Asking never waits: the answer
/// comes on the receiver after the view's next frame drawn, never for a view the renderer does not draw.
pub(crate) trait GamePickView {
  /// Asks what the view draws under `at`.
  fn pick(&self, at: DeveloperViewClick) -> Receiver<XrfResult<RenderPick>>;
}
