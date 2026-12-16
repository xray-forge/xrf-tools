use xrf_game_state::GameLoadSource;

use crate::save::game_save_ask::GameSaveAsk;

/// Effect a line of the server's commands asks of play beyond the running game, applied by the console's runner once
/// the line ran, in the order asked: a stop lets the view go before the loop's thread is joined, which a command
/// stopping the game within its line could not.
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
  /// Save of the running game, written off the loop's thread; the line answers once written.
  Save(GameSaveAsk),
}

impl GameServerEffect {
  /// Returns whether it stops the game running or loading: a start or a stop, before which a run showing the game lets
  /// its view go of the level.
  pub fn is_stopping(&self) -> bool {
    matches!(self, Self::Start { .. } | Self::Stop)
  }
}
