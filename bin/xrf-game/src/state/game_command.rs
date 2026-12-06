use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::MovementCommand;
use xrf_game_navigation::PatrolCommand;
use xrf_game_weapons::WeaponCommand;

use crate::state::game_attack_command::GameAttackCommand;
use crate::state::game_level_entry::GameLevelEntry;
use crate::state::game_spawn_command::GameSpawnCommand;
use crate::time::game_time_command::GameTimeCommand;

/// External change to the game state, routed to its system.
#[derive(Debug)]
pub enum GameCommand {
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
  ReplaceLevel(Box<GameLevelEntry>),
  /// Creates a monster or stalker online ahead of the player.
  Spawn(GameSpawnCommand),
  /// Tells a creature to attack another with its firearm, or to stop.
  Attack(GameAttackCommand),
}
