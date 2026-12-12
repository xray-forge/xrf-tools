use xrf_game_inventory::InventoryCommand;
use xrf_game_inventory::QuickSlots;
use xrf_game_ui::{UiInventory, UiInventoryAction, UiInventoryItem, UiInventoryQuick};

use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_item_frame::GameItemFrame;

/// The player's inventory window over the frame: `xrf-game-ui`'s model of it, and the inventory command each click
/// asks for.
pub(crate) struct GameInventoryWindow;

impl GameInventoryWindow {
  /// The window of `inventory`: its weight, the four quick slots, each named one with its count, and every item.
  pub(crate) fn create(inventory: &GameInventoryFrame) -> UiInventory {
    UiInventory {
      weight: format!("{:.1} of {:.1} kg", inventory.weight_kg, inventory.max_weight_kg),
      quick: (1..=QuickSlots::COUNT as u8)
        .map(|slot| UiInventoryQuick {
          slot,
          text: inventory
            .quick
            .iter()
            .find(|quick| quick.slot == slot)
            .map(|quick| format!("{} x{}", quick.section, quick.count)),
        })
        .collect(),
      items: inventory.items.iter().map(Self::create_item).collect(),
    }
  }

  /// The command `action` asks of `owner`'s inventory as the window showed `inventory`; `None` for closing, which is
  /// the window's, and for a quick slot set from an item no longer held.
  pub(crate) fn read(
    action: UiInventoryAction,
    inventory: &GameInventoryFrame,
    owner: u64,
  ) -> Option<InventoryCommand> {
    match action {
      UiInventoryAction::Use { item } => Some(InventoryCommand::Use { owner, item }),
      UiInventoryAction::Drop { item } => Some(InventoryCommand::Drop { owner, item }),
      UiInventoryAction::SetQuick { slot, item } => {
        inventory
          .items
          .iter()
          .find(|held| held.id.get_raw() == item)
          .map(|held| InventoryCommand::SetQuick {
            owner,
            slot,
            section: Some(held.section.clone()),
          })
      }
      UiInventoryAction::ClearQuick { slot } => Some(InventoryCommand::SetQuick {
        owner,
        slot,
        section: None,
      }),
      UiInventoryAction::Close => None,
    }
  }

  fn create_item(item: &GameItemFrame) -> UiInventoryItem {
    UiInventoryItem {
      id: item.id.get_raw(),
      name: item.section.clone(),
      place: item.place.to_string(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
      is_usable: item.uses_left.is_some_and(|uses| uses > 0),
      is_eatable: item.uses_left.is_some(),
    }
  }
}
