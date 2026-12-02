use std::sync::mpsc::Sender;

use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;

/// Screenshot request to play: kind, filing place and the reply channel for the result.
#[derive(Debug)]
pub(crate) struct GameScreenshotAsk {
  /// Picture content.
  pub kind: GameScreenshotKind,
  /// Filing place.
  pub place: GameScreenshotPlace,
  /// Reply channel for the written file or the reason none was.
  pub reply: Sender<GameScreenshotAnswer>,
}
