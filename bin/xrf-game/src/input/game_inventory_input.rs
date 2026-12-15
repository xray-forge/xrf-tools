use xrf_game_inventory::InventoryCommand;
use xrf_game_state::{GameControl, GameInventoryModel};

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::screen::game_screen::GameScreen;

/// Inventory keys read against the player's latest inventory model: use is the player's `GameControl::Use`, which the
/// loop resolves at its tick against what the player looks at then, taking an item or telling a holder searched; drop
/// drops the item in hand; a slot key takes its item in hand or puts it away (`CInventory::Action`'s `kWPN_1` to
/// `kWPN_6`); a quick use key uses what its quick slot names (`kQUICK_USE_1` to `kQUICK_USE_4`); the inventory key
/// opens its window.
pub(crate) struct GameInventoryInput;

impl GameInventoryInput {
  /// Returns what `press` asks of the player holding `inventory`; `None` for other keys, or dropping with empty hands
  /// or before the inventory's first model.
  pub(crate) fn read(press: GameBindingPress, inventory: Option<&GameInventoryModel>) -> Option<GameInventoryAsk> {
    let command: InventoryCommand = match press {
      GameBindingPress::Use => return Some(GameInventoryAsk::Control(GameControl::Use)),
      GameBindingPress::Drop => InventoryCommand::Drop {
        item: inventory?.find_active_item()?.get_raw(),
      },
      GameBindingPress::Slot(slot) => InventoryCommand::Activate { slot },
      GameBindingPress::QuickUse(slot) => InventoryCommand::UseQuick { slot },
      GameBindingPress::Inventory => return Some(GameInventoryAsk::Open(GameScreen::Inventory)),
      GameBindingPress::Movement(_)
      | GameBindingPress::Noclip
      | GameBindingPress::Weapon(_)
      | GameBindingPress::Screenshot
      | GameBindingPress::QuickSave
      | GameBindingPress::QuickLoad
      | GameBindingPress::Pause => return None,
    };

    Some(GameInventoryAsk::Control(GameControl::Inventory(command)))
  }
}
