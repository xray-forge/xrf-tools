use serde::{Deserialize, Serialize};

use crate::state::game_command_kind::GameCommandKind;
use crate::state::game_command_source::GameCommandSource;
use crate::state::level::game_level_entry::GameLevelEntry;

/// External change to the game state, with who sent it.
///
/// `L` is the payload of a level replacement: the level built beside the loop, or in a recording the data that names
/// it. All other commands are the same in both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameCommand<L = Box<GameLevelEntry>> {
  pub source: GameCommandSource,
  pub kind: GameCommandKind<L>,
}

impl<L> GameCommand<L> {
  /// Returns the command with its level payload borrowed and everything else copied.
  pub fn borrow_level(&self) -> GameCommand<&L> {
    GameCommand {
      source: self.source,
      kind: self.kind.borrow_level(),
    }
  }

  /// Returns the command with its level payload converted by `turn` and everything else unchanged.
  ///
  /// # Errors
  ///
  /// Returns the error of `turn`.
  pub fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameCommand<M>, E> {
    Ok(GameCommand {
      source: self.source,
      kind: self.kind.try_map_level(turn)?,
    })
  }
}
