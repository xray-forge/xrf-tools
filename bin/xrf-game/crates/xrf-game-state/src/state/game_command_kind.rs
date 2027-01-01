use serde::{Deserialize, Serialize};

use crate::state::game_control_command::GameControlCommand;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_entry::GameLevelEntry;

/// Change a [`crate::GameCommand`] asks for: an instruction to one creature's controller, or a change of the world.
///
/// `L` is the payload of a level replacement, as in the command.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameCommandKind<L = Box<GameLevelEntry>> {
  /// Instructs one creature, as a player's keys or a network peer would.
  Control(GameControlCommand),
  /// Changes the world directly: a pose, game time, a level, a difficulty, or what an action does.
  World(GameWorldCommand<L>),
}

impl<L> GameCommandKind<L> {
  /// Returns the kind with its level payload borrowed and everything else copied.
  pub(crate) fn borrow_level(&self) -> GameCommandKind<&L> {
    match self {
      Self::Control(command) => GameCommandKind::Control(command.clone()),
      Self::World(command) => GameCommandKind::World(command.borrow_level()),
    }
  }

  /// Returns the kind with its level payload converted by `turn` and everything else unchanged.
  ///
  /// # Errors
  ///
  /// Returns the error of `turn`.
  pub(crate) fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameCommandKind<M>, E> {
    Ok(match self {
      Self::Control(command) => GameCommandKind::Control(command),
      Self::World(command) => GameCommandKind::World(command.try_map_level(turn)?),
    })
  }
}
