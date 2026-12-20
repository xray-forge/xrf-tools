use xrf_game_console::{ConsoleAnswer, Pending};

use crate::session::game_load_source::GameLoadSource;

/// Effect a line of the server's commands asks of play beyond the running game, applied by the console's runner once
/// the line ran, in the order asked: the line borrows the running game, which a start or a stop within it would end.
#[derive(Debug)]
pub enum GameServerEffect {
  /// Quits after the frame.
  Quit,
  /// Stops any game running or loading, then starts `game` from spawn `spawn`.
  Start { spawn: String, game: GameLoadSource },
  /// Stops any game running or loading, back to no game.
  Stop,
  /// Moves the game played to game graph level `level`, named as the graph names it.
  JumpToLevel { level: String },
  /// Reads game graph level `level`, named as the graph names it, while the game plays on, and keeps it loaded.
  PreloadLevel { level: String },
  /// Follows the command the line sent and was answered for before the loop took it, as while the game is paused, until
  /// its `outcome` comes: the runner, which knows the line, tells a refusal ([`GameFollowedLine`]).
  ///
  /// [`GameFollowedLine`]: crate::GameFollowedLine
  Follow { outcome: Pending<ConsoleAnswer> },
}
