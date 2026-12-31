use serde::{Deserialize, Serialize};
use xrf_game_contract::{MovementHeading, WeaponCommand};
use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::MovementInput;

/// Instruction to a creature's controller, like the keys of X-Ray's actor.
///
/// Input and heading change its intent, the use key and firearm commands join its requests, and inventory commands
/// change its inventory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameControl {
  /// Input already mapped through bindings, with its time on the platform event clock.
  Input(MovementInput),
  /// Absolute heading presentation turned the view to; movement follows it but never turns the view.
  Face(MovementHeading),
  /// Fires, aims, reloads or changes the mode of the weapon in hand, or throws it.
  Weapon(WeaponCommand),
  /// Takes, puts, moves, drops, uses or equips an item.
  Inventory(InventoryCommand),
  /// Uses what the creature looks at when the next tick runs, as X-Ray's use key does: takes the item, or reports the
  /// holder as searched (`GameEvent::Search`).
  Use,
}
