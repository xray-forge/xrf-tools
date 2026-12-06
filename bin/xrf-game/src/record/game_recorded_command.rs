use serde::{Deserialize, Serialize};
use xrf_error::XrfResult;
use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::MovementCommand;
use xrf_game_navigation::PatrolCommand;
use xrf_game_weapons::WeaponCommand;

use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_command::GameCommand;
use crate::state::game_level_entry::GameLevelEntry;
use crate::state::game_spawn_command::GameSpawnCommand;
use crate::time::game_time_command::GameTimeCommand;

/// Command as a recording keeps it: the game commands as plain values. A level change carries a level built beside the
/// loop, which no line can hold, so it is kept by the level's name and a replay builds that level again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameRecordedCommand {
  Movement(MovementCommand),
  /// Time change.
  Time(GameTimeCommand),
  /// Patrol walk started or ended.
  Patrol(PatrolCommand),
  /// Item taken, moved, dropped, given or taken in hand.
  Inventory(InventoryCommand),
  /// Firearm fired, aimed, reloaded or switched.
  Weapon(WeaponCommand),
  /// Level entered, by its game graph name.
  ReplaceLevel {
    level: String,
  },
  /// Monster or stalker created ahead of the player.
  Spawn(GameSpawnCommand),
  /// Attack ordered or ended.
  Attack(GameAttackCommand),
}

impl GameRecordedCommand {
  /// Creates the recorded form of `command`.
  pub fn of(command: &GameCommand) -> Self {
    match command {
      GameCommand::Movement(command) => Self::Movement(*command),
      GameCommand::Time(command) => Self::Time(*command),
      GameCommand::Patrol(command) => Self::Patrol(command.clone()),
      GameCommand::Inventory(command) => Self::Inventory(command.clone()),
      GameCommand::Weapon(command) => Self::Weapon(*command),
      GameCommand::ReplaceLevel(entry) => Self::ReplaceLevel {
        level: entry.name.clone(),
      },
      GameCommand::Spawn(command) => Self::Spawn(command.clone()),
      GameCommand::Attack(command) => Self::Attack(*command),
    }
  }

  /// Converts the recorded command back into the game command, building a level entered with `load`.
  ///
  /// # Errors
  ///
  /// Returns `load`'s error for a level that does not build.
  pub fn into_command(self, load: &mut impl FnMut(&str) -> XrfResult<GameLevelEntry>) -> XrfResult<GameCommand> {
    Ok(match self {
      Self::Movement(command) => GameCommand::Movement(command),
      Self::Time(command) => GameCommand::Time(command),
      Self::Patrol(command) => GameCommand::Patrol(command),
      Self::Inventory(command) => GameCommand::Inventory(command),
      Self::Weapon(command) => GameCommand::Weapon(command),
      Self::ReplaceLevel { level } => GameCommand::ReplaceLevel(Box::new(load(&level)?)),
      Self::Spawn(command) => GameCommand::Spawn(command),
      Self::Attack(command) => GameCommand::Attack(command),
    })
  }
}
