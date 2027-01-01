use xrf_game_inventory::{InventoryCommand, QuickSlots};
use xrf_game_objects::EntityName;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel};
use xrf_game_ui::{UiInventory, UiInventoryAction, UiInventoryItem, UiInventoryQuick, UiItemPicture};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::screen::game_player_request::GamePlayerRequest;

/// Conversion between the inventory model and `xrf-game-ui`'s inventory window.
pub(crate) struct GameInventoryWindow;

impl GameInventoryWindow {
  /// Creates the window of `inventory`: its weight, quick slots and items, with names from `catalog` and pictures from
  /// `icons`.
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
            .map(|quick| format!("{} x{}", quick.entity, quick.count)),
        })
        .collect(),
      items: inventory
        .items
        .iter()
        .map(|item| Self::create_item(item, catalog, icons))
        .collect(),
    }
  }

  /// Returns the player's request for the window's `action`.
  pub(crate) fn read(action: UiInventoryAction) -> GamePlayerRequest {
    GamePlayerRequest::Control(GameControl::Inventory(match action {
      UiInventoryAction::Use { item } => InventoryCommand::Use { item },
      UiInventoryAction::Open { item } => return GamePlayerRequest::Open(item),
      UiInventoryAction::Drop { item } => InventoryCommand::Drop { item },
      UiInventoryAction::SetQuick { slot, entity } => InventoryCommand::SetQuick {
        slot,
        entity: Some(EntityName::new(&entity)),
      },
      UiInventoryAction::ClearQuick { slot } => InventoryCommand::SetQuick { slot, entity: None },
      UiInventoryAction::Close => return GamePlayerRequest::Close,
    }))
  }

  /// Creates the row of `item`, from its entity alone when `catalog` does not list it.
  fn create_item(item: &GameItemModel, catalog: Option<&GameItemCatalog>, icons: &GameItemIcons) -> UiInventoryItem {
    let listed: Option<&GameCatalogItem> = catalog.and_then(|catalog| catalog.get(&item.entity));

    UiInventoryItem {
      id: item.id.get_raw(),
      name: listed.map_or_else(|| item.entity.to_string(), |listed| listed.name.clone()),
      entity: item.entity.to_string(),
      picture: listed.map(|listed| UiItemPicture {
        cells: [listed.item.icon.cells.columns, listed.item.icon.cells.rows],
        uri: icons.find_uri(listed).map(String::from),
      }),
      place: item.place.clone().unwrap_or_default(),
      weight: format!("{:.2} kg", item.weight_kg),
      uses: item.describe_uses(),
      contents: item.contents,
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
