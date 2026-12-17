use xrf_game_inventory::{InventoryCommand, QuickSlots};
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel};
use xrf_game_ui::{UiInventory, UiInventoryAction, UiInventoryItem, UiInventoryQuick, UiItemPicture};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::screen::game_player_ask::GamePlayerAsk;

/// The player's inventory window over its model: `xrf-game-ui`'s model of it, and what each click asks of the
/// game.
pub(crate) struct GameInventoryWindow;

impl GameInventoryWindow {
  /// The window of `inventory`: its weight, the four quick slots, each named one with its count, and every item, as
  /// the tree's `catalog` shows it with the pictures `icons` holds.
  pub(crate) fn create(
    inventory: &GameInventoryModel,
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

  /// What `action` asks of the player's inventory.
  pub(crate) fn read(action: UiInventoryAction) -> GamePlayerAsk {
    GamePlayerAsk::Control(GameControl::Inventory(match action {
      UiInventoryAction::Use { item } => InventoryCommand::Use { item },
      UiInventoryAction::Drop { item } => InventoryCommand::Drop { item },
      UiInventoryAction::SetQuick { slot, section } => InventoryCommand::SetQuick {
        slot,
        section: Some(section),
      },
      UiInventoryAction::ClearQuick { slot } => InventoryCommand::SetQuick { slot, section: None },
      UiInventoryAction::Close => return GamePlayerAsk::Close,
    }))
  }

  /// The row of `item`, named, pictured and described as `catalog` lists its section, else by its section alone.
  fn create_item(item: &GameItemModel, catalog: Option<&GameItemCatalog>, icons: &GameItemIcons) -> UiInventoryItem {
    let listed: Option<&GameCatalogItem> = catalog.and_then(|catalog| catalog.get(&item.section));

    UiInventoryItem {
      id: item.id.get_raw(),
      name: listed.map_or_else(|| item.section.clone(), |listed| listed.name.clone()),
      section: item.section.clone(),
      picture: listed.map(|listed| UiItemPicture {
        cells: [listed.item.icon.cells.columns, listed.item.icon.cells.rows],
        uri: icons.find_uri(&listed.item.icon).map(String::from),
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
      is_droppable: !item.is_kept,
      is_eatable: item.uses_left.is_some(),
    }
  }
}
