use crate::save::game_load_ask::GameLoadAsk;
use crate::save::game_save_ask::GameSaveAsk;
use crate::screenshot::game_screenshot_ask::GameScreenshotAsk;
use crate::session::game_load_source::GameLoadSource;

/// Effect a console line asks of play beyond settings and the running game, applied after the line runs.
#[derive(Debug)]
pub(crate) enum GameConsoleEffect {
  /// Quits after the frame.
  Quit,
  /// Stops any game running or loading, then starts `game` from spawn `spawn`.
  Start { spawn: String, game: GameLoadSource },
  /// Stops any game running or loading, back to no game.
  Stop,
  /// Moves the game played to game graph level `level`, named as the graph names it.
  JumpToLevel { level: String },
  /// Screenshot of the drawn view, handed to the writer; the line answers once saved.
  Screenshot(GameScreenshotAsk),
  /// Save of the running game, written off the loop's thread; the line answers once written.
  Save(GameSaveAsk),
  /// Load of a save, in place of the running game or as a new session; the line answers once loaded or opening.
  Load(GameLoadAsk),
}
