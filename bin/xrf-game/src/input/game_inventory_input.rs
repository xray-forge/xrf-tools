use xrf_game_inventory::InventoryCommand;

use crate::input::game_binding_press::GameBindingPress;
use crate::input::game_inventory_ask::GameInventoryAsk;
use crate::screen::game_screen::GameScreen;
use crate::state::game_frame::GameFrame;
use crate::state::game_look_target::GameLookTarget;

/// Inventory keys read against the latest frame: use takes the item looked at by the call-of-duty pickup's rule
/// (`CActor::PickupModeUpdate_COD`) or searches the holder looked at in the search window; drop drops the item in hand;
/// a slot key takes its item in hand or puts it away (`CInventory::Action`'s `kWPN_1` to `kWPN_6`); a quick use key
/// uses what its quick slot names (`kQUICK_USE_1` to `kQUICK_USE_4`); the inventory key opens its window. The loop
/// checks the reach again when it takes or searches; the state found what is looked at, sight tested.
pub(crate) struct GameInventoryInput;

impl GameInventoryInput {
  /// Returns what `press` asks in `frame`; `None` for other keys, with nothing looked at, or dropping with empty hands.
  pub(crate) fn read(press: GameBindingPress, frame: &GameFrame) -> Option<GameInventoryAsk> {
    let owner: u64 = frame.player.get_raw();
    let command: InventoryCommand = match press {
      GameBindingPress::Use => match frame.looked_at? {
        GameLookTarget::Item(item) => InventoryCommand::Take {
          owner,
          item: item.get_raw(),
        },
        GameLookTarget::Holder(holder) => return Some(GameInventoryAsk::Open(GameScreen::Search { holder })),
      },
      GameBindingPress::Drop => InventoryCommand::Drop {
        owner,
        item: frame.active_item?.get_raw(),
      },
      GameBindingPress::Slot(slot) => InventoryCommand::Activate { owner, slot },
      GameBindingPress::QuickUse(slot) => InventoryCommand::UseQuick { owner, slot },
      GameBindingPress::Inventory => return Some(GameInventoryAsk::Open(GameScreen::Inventory)),
      GameBindingPress::Movement(_)
      | GameBindingPress::Weapon(_)
      | GameBindingPress::Screenshot
      | GameBindingPress::QuickSave
      | GameBindingPress::QuickLoad => return None,
    };

    Some(GameInventoryAsk::Command(command))
  }
}
