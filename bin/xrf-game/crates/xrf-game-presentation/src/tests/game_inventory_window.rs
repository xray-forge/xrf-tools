//! The inventory window over its model: what it shows of each item and quick slot, and the command each click asks.

use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_objects::ObjectId;
use xrf_game_state::{GameControl, GameInventoryModel, GameItemModel, GameQuickModel};
use xrf_game_ui::{UiInventory, UiInventoryAction, UiInventoryItem, UiInventoryQuick, UiItemPicture};
use xrf_icon_renderer::{IconRenderConfig, IconView};
use xrf_item::{Item, ItemCategory, ItemCells, ItemIcon, ItemIconRender, ItemIconSource};
use xrf_math::Rect;

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::screen::game_player_ask::GamePlayerAsk;

/// A rifle in slot 3, bread of one use and a spent flask in the ruck, the bread named in quick slot 2.
fn inventory() -> GameInventoryModel {
  let item = |id: u64, section: &str, place: ItemPlace, uses_left: Option<u8>| GameItemModel {
    id: ObjectId::of_raw(id).expect("an id"),
    section: String::from(section),
    place: Some(place),
    weight_kg: 0.5,
    uses_left,
    // The flask stands for a quest item.
    is_kept: section == "flask",
  };

  GameInventoryModel {
    items: vec![
      item(12, "wpn_ak74", ItemPlace::Slot(3), None),
      item(13, "bread", ItemPlace::Ruck, Some(1)),
      item(14, "flask", ItemPlace::Ruck, Some(0)),
    ],
    active_slot: 3,
    quick: vec![GameQuickModel {
      slot: 2,
      section: String::from("bread"),
      count: 1,
    }],
    weight_kg: 1.5,
    max_weight_kg: 50.0,
  }
}

/// A catalog listing the bread alone.
fn catalog() -> GameItemCatalog {
  GameItemCatalog::of(vec![GameCatalogItem {
    item: Item {
      section: String::from("bread"),
      category: ItemCategory::Food,
      icon: ItemIcon {
        cells: ItemCells { columns: 1, rows: 1 },
        source: ItemIconSource::Sheet {
          cells: Rect::new(2, 1, 1, 1),
        },
      },
      visual: None,
      icon_render: ItemIconRender::Category,
      addons: None,
      light_color: None,
    },
    render: Some(IconRenderConfig::from(IconView::SMALL)),
    class: String::from("II_FOOD"),
    name: String::from("Bread loaf"),
    description: vec![String::from("Fresh.")],
    weight: 0.3,
    cost: 10,
  }])
}

#[test]
fn shows_the_weight_every_quick_slot_and_each_item_with_what_it_allows() {
  let window: UiInventory = GameInventoryWindow::create(&inventory(), Some(&catalog()), &GameItemIcons::default());

  assert_eq!(window.weight, "1.5 of 50.0 kg");
  assert_eq!(
    window.quick,
    (1..=4)
      .map(|slot| UiInventoryQuick {
        slot,
        text: (slot == 2).then(|| String::from("bread x1")),
      })
      .collect::<Vec<_>>()
  );
  assert_eq!(
    window.items[1],
    UiInventoryItem {
      id: 13,
      name: String::from("Bread loaf"),
      section: String::from("bread"),
      // Sized by its cells while its picture is not decoded.
      picture: Some(UiItemPicture {
        cells: [1, 1],
        uri: None,
      }),
      place: String::from("ruck"),
      weight: String::from("0.50 kg"),
      uses: Some(String::from("1 use left")),
      details: vec![String::from("10 RU"), String::from("Fresh.")],
      is_usable: true,
      is_droppable: true,
      is_eatable: true,
    }
  );
  assert_eq!(
    window.items[0].name, "wpn_ak74",
    "a section the catalog lacks shows as itself"
  );
  assert_eq!(window.items[0].picture, None);
  assert!(!window.items[2].is_droppable, "an item its owner keeps");
  assert!(
    !window.items[0].is_eatable && !window.items[0].is_usable,
    "a rifle is neither"
  );
  assert!(
    window.items[2].is_eatable && !window.items[2].is_usable,
    "a spent flask goes to a quick slot, as its section may be carried again, but has no use"
  );
}

#[test]
fn asks_the_command_each_click_names_and_its_screen_closed_by_the_close_button() {
  for (action, command) in [
    (UiInventoryAction::Use { item: 13 }, InventoryCommand::Use { item: 13 }),
    (
      UiInventoryAction::Drop { item: 12 },
      InventoryCommand::Drop { item: 12 },
    ),
    (
      UiInventoryAction::SetQuick {
        slot: 4,
        section: String::from("bread"),
      },
      InventoryCommand::SetQuick {
        slot: 4,
        section: Some(String::from("bread")),
      },
    ),
    (
      UiInventoryAction::ClearQuick { slot: 2 },
      InventoryCommand::SetQuick { slot: 2, section: None },
    ),
  ] {
    assert_eq!(
      GameInventoryWindow::read(action),
      GamePlayerAsk::Control(GameControl::Inventory(command))
    );
  }

  assert_eq!(
    GameInventoryWindow::read(UiInventoryAction::Close),
    GamePlayerAsk::Close
  );
}
