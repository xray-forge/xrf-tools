use serde::{Deserialize, Serialize};

use crate::state::game_control_command::GameControlCommand;
use crate::state::game_world_command::GameWorldCommand;
use crate::state::level::game_level_entry::GameLevelEntry;

/// External change to the game state, routed to its system, by what it does: a creature's controller told what to do,
/// or a change of the world no controller makes. `L` is what a level replacement carries: the level built beside the
/// loop for the state to enter, or, in a recording, what names it (`GameRecordedCommand`), since no line holds a built
/// level; every other command is the same plain value in both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameCommand<L = Box<GameLevelEntry>> {
  /// Tells the creature it names what to do, as a player's keys or a network peer would.
  Control(GameControlCommand),
  /// Changes the world past any creature's controller: a pose, game time, a patrol, a level, a spawn, an order.
  World(GameWorldCommand<L>),
}

impl<L> GameCommand<L> {
  /// Returns the command with its level replacement's level borrowed, every other command copied.
  pub fn borrow_level(&self) -> GameCommand<&L> {
    match self {
      Self::Control(command) => GameCommand::Control(command.clone()),
      Self::World(command) => GameCommand::World(command.borrow_level()),
    }
  }

  /// Returns the command with its level replacement's level turned by `turn`, every other command as it is.
  ///
  /// # Errors
  ///
  /// Returns `turn`'s error.
  pub fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameCommand<M>, E> {
    Ok(match self {
      Self::Control(command) => GameCommand::Control(command),
      Self::World(command) => GameCommand::World(command.try_map_level(turn)?),
    })
  }
}
