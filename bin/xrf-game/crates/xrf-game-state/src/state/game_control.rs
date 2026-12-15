use serde::{Deserialize, Serialize};
use xrf_game_contract::{MovementHeading, WeaponCommand};
use xrf_game_inventory::InventoryCommand;
use xrf_game_movement::MovementInput;

/// What a creature's controller is told, as X-Ray's actor takes its keys: held input, the heading and the use key to
/// its intent, the firearm's asks to the hands it drives, and changes of its own inventory.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum GameControl {
  /// Input already mapped through bindings, with its time on the platform event clock.
  Input(MovementInput),
  /// The absolute heading presentation turned the view to; movement moves along it but never turns the view itself.
  Face(MovementHeading),
  /// Fires, aims, reloads or switches the mode of the firearm in the creature's hands.
  Weapon(WeaponCommand),
  /// Takes, puts, moves, drops, uses or takes in hand one of the creature's items.
  Inventory(InventoryCommand),
  /// Acts on what the creature looks at as the next tick finds it, as X-Ray's use key does: takes the item, or tells
  /// the holder searched (`GameEvent::Search`).
  Use,
}
