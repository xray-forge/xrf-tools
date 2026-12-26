use xrf_game_console::{ConsoleAnswer, Pending};

use crate::session::game_load_source::GameLoadSource;

/// Effect a console line requests beyond the running game. The console's runner applies the effects in order after the
/// line returns, as the line borrows the game a start or a stop ends.
#[derive(Debug)]
pub enum GameServerEffect {
  /// Quits after the frame.
  Quit,
  /// Stops any running or loading game, then starts `game` from spawn `spawn`.
  Start { spawn: String, game: GameLoadSource },
  /// Stops any running or loading game.
  Stop,
  /// Moves the running game to game graph level `level`, named as the graph names it.
  JumpToLevel { level: String },
  /// Reads game graph level `level`, named as the graph names it, while the game plays on, and keeps it loaded.
  PreloadLevel { level: String },
  /// Follows a command answered before the loop took it, as while the game is paused, until its `outcome` comes. The
  /// runner reports a refusal through [`GameFollowedLine`].
  ///
  /// [`GameFollowedLine`]: crate::GameFollowedLine
  Follow { outcome: Pending<ConsoleAnswer> },
}
