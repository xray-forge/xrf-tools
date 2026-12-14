use serde::{Deserialize, Serialize};
use xrf_game_contract::WeaponCommand;
use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::MovementCommand;
use xrf_game_navigation::PatrolCommand;

use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_level_entry::GameLevelEntry;
use crate::state::game_spawn_command::GameSpawnCommand;
use crate::time::game_time_command::GameTimeCommand;

/// External change to the game state, routed to its system. `L` is what a level replacement carries: the level built
/// beside the loop for the state to enter, or, in a recording, what names it (`GameRecordedCommand`), since no line
/// holds a built level; every other command is the same plain value in both.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameCommand<L = Box<GameLevelEntry>> {
  Movement(MovementCommand),
  /// Changes game time: its factor, or an advance to a time of day.
  Time(GameTimeCommand),
  /// Starts or ends a creature's patrol walk.
  Patrol(PatrolCommand),
  /// Takes, moves, drops, gives or takes in hand an owner's item.
  Inventory(InventoryCommand),
  /// Fires, aims, reloads or switches the mode of the player's firearm in hand.
  Weapon(WeaponCommand),
  /// Replaces the played level from the next tick, placing the player at its start and keeping game progress.
  ReplaceLevel(L),
  /// Creates a monster or stalker online ahead of the player.
  Spawn(GameSpawnCommand),
  /// Tells a creature to attack another with its firearm, or to stop.
  Attack(GameAttackCommand),
}

impl<L> GameCommand<L> {
  /// Returns the command with its level replacement's level borrowed, every other command copied.
  pub fn borrow_level(&self) -> GameCommand<&L> {
    match self {
      Self::Movement(command) => GameCommand::Movement(*command),
      Self::Time(command) => GameCommand::Time(*command),
      Self::Patrol(command) => GameCommand::Patrol(command.clone()),
      Self::Inventory(command) => GameCommand::Inventory(command.clone()),
      Self::Weapon(command) => GameCommand::Weapon(*command),
      Self::ReplaceLevel(level) => GameCommand::ReplaceLevel(level),
      Self::Spawn(command) => GameCommand::Spawn(command.clone()),
      Self::Attack(command) => GameCommand::Attack(*command),
    }
  }

  /// Returns the command with its level replacement's level turned by `turn`, every other command as it is.
  ///
  /// # Errors
  ///
  /// Returns `turn`'s error.
  pub fn try_map_level<M, E>(self, turn: impl FnOnce(L) -> Result<M, E>) -> Result<GameCommand<M>, E> {
    Ok(match self {
      Self::Movement(command) => GameCommand::Movement(command),
      Self::Time(command) => GameCommand::Time(command),
      Self::Patrol(command) => GameCommand::Patrol(command),
      Self::Inventory(command) => GameCommand::Inventory(command),
      Self::Weapon(command) => GameCommand::Weapon(command),
      Self::ReplaceLevel(level) => GameCommand::ReplaceLevel(turn(level)?),
      Self::Spawn(command) => GameCommand::Spawn(command),
      Self::Attack(command) => GameCommand::Attack(command),
    })
  }
}
