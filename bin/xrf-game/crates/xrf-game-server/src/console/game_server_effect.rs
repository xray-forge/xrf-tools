use std::sync::mpsc::Sender;

use xrf_game_state::GameLoadSource;

use crate::save::game_load_ask::GameLoadAsk;
use crate::save::game_save_ask::GameSaveAsk;
use crate::save::game_save_delete_ask::GameSaveDeleteAsk;
use crate::save::game_saves_listed::GameSavesListed;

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
  /// Load of a save, in place of the running game or as a new session; the line answers once loaded or opening.
  Load(GameLoadAsk),
  /// Listing of every save, newest first, answered through the sender once read.
  ListSaves(Sender<GameSavesListed>),
  /// Deletion of a save and its backup; the line answers once deleted.
  DeleteSave(GameSaveDeleteAsk),
}

impl GameServerEffect {
  /// Returns whether it stops the game running or loading: a start or a stop, before which a run showing the game lets
  /// its view go of the level.
  pub fn is_stopping(&self) -> bool {
    matches!(self, Self::Start { .. } | Self::Stop)
  }
}
