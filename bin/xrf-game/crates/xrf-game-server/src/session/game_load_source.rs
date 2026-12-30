use std::sync::Arc;

use xrf_game_save::SaveRead;
use xrf_game_state::{NewGame, NewGameOptions};

/// Game a load opens: a new one, a recorded one or a save.
#[derive(Clone, Debug, PartialEq)]
pub enum GameLoadSource {
  /// New game with these options. What they leave out comes from the tree's definitions.
  New(NewGameOptions),
  /// Very game that a recording names, whatever the tree's definitions say of new games. It opens on `level`, the one
  /// of the save that the recording starts from, or without one where the player is placed.
  Recorded { game: NewGame, level: Option<String> },
  /// Save `read` from the store and shown by `name`. It opens on the level it was made on.
  Saved { name: String, read: Arc<SaveRead> },
}

impl GameLoadSource {
  /// Returns the name a load of the game is told by: its save or its definition, as far as it is chosen.
  pub(crate) fn get_name(&self) -> &str {
    match self {
      Self::New(options) => options.game.as_deref().unwrap_or("a new game"),
      Self::Recorded { .. } => "a recorded game",
      Self::Saved { name, read: _ } => name,
    }
  }
}
