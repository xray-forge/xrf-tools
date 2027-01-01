use std::sync::mpsc::Sender;

use crate::layer::game_layer_context::GameLayerContext;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_place::GameScreenshotPlace;

/// Request for a screenshot.
///
/// A console line's request is taken after the line ran and the server's effects applied; the bridge's capture is taken
/// at once.
#[derive(Debug)]
pub struct GameScreenshotRequest {
  /// Content of the picture.
  pub kind: GameScreenshotKind,
  /// Location the file is saved to.
  pub place: GameScreenshotPlace,
  /// Channel for the result.
  pub reply: Sender<GameScreenshotAnswer>,
}

impl GameScreenshotRequest {
  /// Log target of every screenshot.
  pub const TARGET: &'static str = "xrf_game_presentation::screenshot";

  /// Takes the screenshot of the current view with the context's `GameScreenshotTaker`.
  pub fn take(self, context: &GameLayerContext<'_>) {
    context.screenshot_taker.take(self, context);
  }

  /// Refuses a screenshot for `reason` on `reply` and logs it.
  pub fn refuse(reply: &Sender<GameScreenshotAnswer>, reason: String) {
    log::warn!(target: Self::TARGET, "Screenshot refused: {reason}");
    // A dropped receiver needs no answer.
    let _ = reply.send(Err(reason));
  }
}
