use std::sync::mpsc::Receiver;

use xrf_error::XrfResult;
use xrf_game_overlay::OverlayViewClick;
use xrf_renderer_contract::RenderPick;

/// View that picks what it draws at a point: the renderer, or a test double.
pub trait GamePickView {
  /// Requests what the view draws at `at`, without waiting.
  ///
  /// The answer comes after the next drawn frame, and never while the view is not drawn.
  fn pick(&self, at: OverlayViewClick) -> Receiver<XrfResult<RenderPick>>;
}
