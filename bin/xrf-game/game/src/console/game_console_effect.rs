use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;

/// What a console line asks of play beyond the settings, which it sets in the store, and the running game, which it
/// reads or sends commands to itself: applied by play after the line runs.
#[derive(Debug)]
pub(crate) enum GameConsoleEffect {
  /// The game quit once the frame is done.
  Quit,
  /// A screenshot taken of the view play draws and handed to the writer, the line answered once it is saved.
  Screenshot(GameScreenshotAsk),
}
