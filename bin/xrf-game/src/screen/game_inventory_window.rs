use xrf_game_inventory::{InventoryCommand, QuickSlots};
use xrf_game_ui::{UiInventory, UiInventoryAction, UiInventoryItem, UiInventoryQuick, UiItemPicture};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_item_frame::GameItemFrame;

/// The player's inventory window over the frame: `xrf-game-ui`'s model of it, and the inventory command each click
/// asks for.
pub(crate) struct GameInventoryWindow;

impl GameInventoryWindow {
  /// The window of `inventory`: its weight, the four quick slots, each named one with its count, and every item, as
  /// the tree's `catalog` shows it with the pictures `icons` holds.
  pub(crate) fn create(
    inventory: &GameInventoryFrame,
    catalog: Option<&GameItemCatalog>,
    icons: &GameItemIcons,
  ) -> UiInventory {
    UiInventory {
      weight: inventory.describe_weight(),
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
      items: inventory
        .items
        .iter()
        .map(|item| Self::create_item(item, catalog, icons))
        .collect(),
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

  /// The row of `item`, named, pictured and described as `catalog` lists its section, else by its section alone.
  fn create_item(item: &GameItemFrame, catalog: Option<&GameItemCatalog>, icons: &GameItemIcons) -> UiInventoryItem {
    let listed: Option<&GameCatalogItem> = catalog.and_then(|catalog| catalog.get(&item.section));

    UiInventoryItem {
      id: item.id.get_raw(),
      name: listed.map_or_else(|| item.section.clone(), |listed| listed.name.clone()),
      section: item.section.clone(),
      picture: listed.map(|listed| UiItemPicture {
        cells: [listed.picture.width, listed.picture.height],
        uri: icons.find_uri(&listed.picture).map(String::from),
      }),
      place: item.describe_place(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
      details: listed.map_or_else(Vec::new, |listed| {
        std::iter::once(format!("{} RU", listed.cost))
          .chain(listed.description.iter().cloned())
          .collect()
      }),
      is_usable: item.uses_left.is_some_and(|uses| uses > 0),
      is_eatable: item.uses_left.is_some(),
    }
  }
}
