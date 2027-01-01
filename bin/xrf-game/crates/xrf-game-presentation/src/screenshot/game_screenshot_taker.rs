use crate::layer::game_layer_context::GameLayerContext;
use crate::screenshot::game_screenshot_request::GameScreenshotRequest;

/// Taker of screenshots, which the assembly puts into the layer context (`GameLayerContext::screenshot_taker`).
///
/// The developer tools' writer implements it, adding the game's state to the picture's metadata.
pub trait GameScreenshotTaker {
  /// Takes the screenshot `request` of the current view, answering on its reply once the file is saved or with the
  /// reason it is not.
  ///
  /// The main thread never waits, and nothing reaches the loop.
  fn take(&self, request: GameScreenshotRequest, context: &GameLayerContext<'_>);
}
