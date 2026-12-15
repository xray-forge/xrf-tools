use crate::layer::game_layer_context::GameLayerContext;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;

/// What takes the shots play is asked for, naming no tool: the developer tools' screenshot writer, which reads where
/// the game stands into the picture's metadata and files it off the main thread. The assembly keeps it among the
/// extensions as `Box<dyn GameScreenshotTaker>` (`GameTools::start`) in every run; a game assembled with none refuses
/// every shot (`GameScreenshotAsk::take`).
pub(crate) trait GameScreenshotTaker {
  /// Takes the shot `ask` asks of the current view in `context`, answering on its reply once the file is saved, or at
  /// once with why not; the main thread never waits and nothing reaches the loop.
  fn take(&self, ask: GameScreenshotAsk, context: &GameLayerContext<'_>);
}
