use serde::{Deserialize, Serialize};

use crate::state::game_control_command::GameControlCommand;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_entry::GameLevelEntry;

/// External change to the game state: an instruction to one creature's controller, or a change of the world.
///
/// `L` is the payload of a level replacement: the level built beside the loop, or in a recording the data that names
/// it. All other commands are the same in both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameCommand<L = Box<GameLevelEntry>> {
  /// Instructs one creature, as a player's keys or a network peer would.
  Control(GameControlCommand),
  /// Changes the world directly: a pose, game time, a patrol, a level, a spawn, an order.
  World(GameWorldCommand<L>),
}

impl<L> GameCommand<L> {
  /// Returns the command with its level payload borrowed and everything else copied.
  pub fn borrow_level(&self) -> GameCommand<&L> {
    match self {
      Self::Control(command) => GameCommand::Control(command.clone()),
      Self::World(command) => GameCommand::World(command.borrow_level()),
    }
  }

  /// Returns the command with its level payload converted by `turn` and everything else unchanged.
  ///
  /// # Errors
  ///
  /// Returns the error of `turn`.
  pub fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameCommand<M>, E> {
    Ok(match self {
      Self::Control(command) => GameCommand::Control(command),
      Self::World(command) => GameCommand::World(command.try_map_level(turn)?),
    })
  }
}
