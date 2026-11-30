use std::sync::mpsc::Sender;

use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;

/// A screenshot asked of play: which kind, where it is filed, and where the file written, or why none was, is
/// answered once the writer is done with it.
#[derive(Debug)]
pub(crate) struct GameScreenshotAsk {
  /// What the picture holds.
  pub kind: GameScreenshotKind,
  /// Where it is filed.
  pub place: GameScreenshotPlace,
  /// Where the file written, or why none was, is answered.
  pub reply: Sender<GameScreenshotAnswer>,
}
