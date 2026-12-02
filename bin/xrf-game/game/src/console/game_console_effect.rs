use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;

/// Effect a console line asks of play beyond settings and the running game, applied after the line runs.
#[derive(Debug)]
pub(crate) enum GameConsoleEffect {
  /// Quits after the frame.
  Quit,
  /// Screenshot of the drawn view, handed to the writer; the line answers once saved.
  Screenshot(GameScreenshotAsk),
}
