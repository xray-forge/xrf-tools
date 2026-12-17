use xrf_game_inventory::InventoryCommand;
use xrf_game_state::{GameControl, GameInventoryModel};

use crate::input::game_binding_press::GameBindingPress;

/// Inventory keys read against the player's latest inventory model: use is the player's `GameControl::Use`, which the
/// loop resolves at its tick against what the player looks at then, taking an item or telling a holder searched; drop
/// drops the item in hand; a slot key takes its item in hand or puts it away (`CInventory::Action`'s `kWPN_1` to
/// `kWPN_6`); a quick use key uses what its quick slot names (`kQUICK_USE_1` to `kQUICK_USE_4`).
pub(crate) struct GameInventoryInput;

impl GameInventoryInput {
  /// Returns what `press` asks of the player holding `inventory`; `None` for other keys, or dropping with empty hands
  /// or before the inventory's first model.
  pub(crate) fn read(press: GameBindingPress, inventory: Option<&GameInventoryModel>) -> Option<GameControl> {
    let command: InventoryCommand = match press {
      GameBindingPress::Use => return Some(GameControl::Use),
      GameBindingPress::Drop => InventoryCommand::Drop {
        item: inventory?.find_active_item()?.get_raw(),
      },
      GameBindingPress::Slot(slot) => InventoryCommand::Activate { slot },
      GameBindingPress::QuickUse(slot) => InventoryCommand::UseQuick { slot },
      GameBindingPress::Movement(_)
      | GameBindingPress::Noclip
      | GameBindingPress::Inventory
      | GameBindingPress::Weapon(_)
      | GameBindingPress::Screenshot
      | GameBindingPress::QuickSave
      | GameBindingPress::QuickLoad
      | GameBindingPress::Pause => return None,
    };

    Some(GameControl::Inventory(command))
  }
}
