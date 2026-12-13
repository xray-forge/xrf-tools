//! The inventory window over the frame: what it shows of each item and quick slot, and the command each click asks.

use xrf_game_inventory::{InventoryCommand, ItemPlace};
use xrf_game_objects::ObjectId;
use xrf_game_ui::{UiInventory, UiInventoryAction, UiInventoryItem, UiInventoryQuick, UiItemPicture};

use crate::catalog::game_catalog_item::GameCatalogItem;
use crate::catalog::game_item_catalog::GameItemCatalog;
use crate::catalog::game_item_category::GameItemCategory;
use crate::catalog::game_item_icons::GameItemIcons;
use crate::catalog::game_item_picture::GameItemPicture;
use crate::screen::game_inventory_window::GameInventoryWindow;
use crate::state::game_inventory_frame::GameInventoryFrame;
use crate::state::game_item_frame::GameItemFrame;
use crate::state::game_quick_frame::GameQuickFrame;

const PLAYER: u64 = 7;

/// A rifle in slot 3, bread of one use and a spent flask in the ruck, the bread named in quick slot 2.
fn inventory() -> GameInventoryFrame {
  let item = |id: u64, section: &str, place: ItemPlace, uses_left: Option<u8>| GameItemFrame {
    id: ObjectId::of_raw(id).expect("an id"),
    section: String::from(section),
    place: Some(place),
    weight_kg: 0.5,
    uses_left,
  };

  GameInventoryFrame {
    items: vec![
      item(12, "wpn_ak74", ItemPlace::Slot(3), None),
      item(13, "bread", ItemPlace::Ruck, Some(1)),
      item(14, "flask", ItemPlace::Ruck, Some(0)),
    ],
    active_slot: 3,
    quick: vec![GameQuickFrame {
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
    section: String::from("bread"),
    category: GameItemCategory::Food,
    class: String::from("II_FOOD"),
    name: String::from("Bread loaf"),
    description: vec![String::from("Fresh.")],
    weight: 0.3,
    cost: 10,
    picture: GameItemPicture {
      x: 2,
      y: 1,
      width: 1,
      height: 1,
    },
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
      is_eatable: true,
    }
  );
  assert_eq!(
    window.items[0].name, "wpn_ak74",
    "a section the catalog lacks shows as itself"
  );
  assert_eq!(window.items[0].picture, None);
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
fn asks_the_players_inventory_command_each_click_names_and_nothing_for_closing_or_an_item_gone() {
  let read = |action: UiInventoryAction| GameInventoryWindow::read(action, &inventory(), PLAYER);

  assert_eq!(
    read(UiInventoryAction::Use { item: 13 }),
    Some(InventoryCommand::Use {
      owner: PLAYER,
      item: 13
    })
  );
  assert_eq!(
    read(UiInventoryAction::Drop { item: 12 }),
    Some(InventoryCommand::Drop {
      owner: PLAYER,
      item: 12
    })
  );
  assert_eq!(
    read(UiInventoryAction::SetQuick { slot: 4, item: 13 }),
    Some(InventoryCommand::SetQuick {
      owner: PLAYER,
      slot: 4,
      section: Some(String::from("bread")),
    })
  );
  assert_eq!(
    read(UiInventoryAction::ClearQuick { slot: 2 }),
    Some(InventoryCommand::SetQuick {
      owner: PLAYER,
      slot: 2,
      section: None,
    })
  );
  assert_eq!(
    read(UiInventoryAction::SetQuick { slot: 1, item: 99 }),
    None,
    "no longer held"
  );
  assert_eq!(read(UiInventoryAction::Close), None);
}
