use std::sync::mpsc::Sender;

use crate::console::game_console_deferred::GameConsoleDeferred;
use crate::layer::game_layer_context::GameLayerContext;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_place::GameScreenshotPlace;

/// Screenshot request to play: kind, filing place and the reply channel for the result. A console line leaves it to
/// play as deferred work; the bridge's capture takes it at once.
#[derive(Debug)]
pub struct GameScreenshotAsk {
  /// Picture content.
  pub kind: GameScreenshotKind,
  /// Filing place.
  pub place: GameScreenshotPlace,
  /// Reply channel for the written file or the reason none was.
  pub reply: Sender<GameScreenshotAnswer>,
}

impl GameScreenshotAsk {
  /// Log target of every shot asked, saved or refused.
  pub const TARGET: &'static str = "xrf_game_presentation::screenshot";

  /// Takes the shot of the current view through the taker the game is assembled with (`GameScreenshotTaker`).
  pub fn take(self, context: &GameLayerContext<'_>) {
    context.screenshot_taker.take(self, context);
  }

  /// Refuses a shot for `reason` on `reply` and logs it.
  pub fn refuse(reply: &Sender<GameScreenshotAnswer>, reason: String) {
    log::warn!(target: Self::TARGET, "Screenshot refused: {reason}");
    // A reply nobody takes any more needs no answer.
    let _ = reply.send(Err(reason));
  }
}

impl GameConsoleDeferred for GameScreenshotAsk {
  /// Takes the shot (`take`).
  fn apply(self: Box<Self>, context: &mut GameLayerContext<'_>) {
    self.take(context);
  }
}
