//! The inventory window: its buttons by what each item allows, and what a click on each answers.

use crate::inventory::ui_inventory::UiInventory;
use crate::inventory::ui_inventory_action::UiInventoryAction;
use crate::inventory::ui_inventory_item::UiInventoryItem;
use crate::inventory::ui_inventory_quick::UiInventoryQuick;
use crate::inventory::ui_inventory_view::UiInventoryView;
use crate::tests::fixtures::{click, list_buttons};

/// A rifle in its slot and bread of two uses in the ruck, named in quick slot 2.
fn inventory() -> UiInventory {
  let item = |id: u64, name: &str, uses: Option<&str>| UiInventoryItem {
    id,
    name: String::from(name),
    place: String::from("ruck"),
    weight: String::from("0.30 kg"),
    uses: uses.map(String::from),
    is_usable: uses.is_some(),
    is_eatable: uses.is_some(),
  };
  let quick = |slot: u8, text: Option<&str>| UiInventoryQuick {
    slot,
    text: text.map(String::from),
  };

  UiInventory {
    weight: String::from("3.5 of 50.0 kg"),
    quick: vec![
      quick(1, None),
      quick(2, Some("bread x1")),
      quick(3, None),
      quick(4, None),
    ],
    items: vec![item(12, "wpn_ak74", None), item(13, "bread", Some("2 uses left"))],
  }
}

fn show(ui: &egui::Ui) -> Vec<UiInventoryAction> {
  UiInventoryView::show(ui, &inventory())
}

#[test]
fn shows_use_and_quick_slot_buttons_for_eatables_alone_drop_for_all_and_emptying_for_named_slots() {
  let mut buttons: Vec<String> = list_buttons(show);

  buttons.sort();

  assert_eq!(
    buttons,
    ["1", "2", "3", "4", "Close window", "Drop", "Drop", "Use", "x"],
    "one use and four quick slot buttons for the bread, one emptying button for slot 2"
  );
}

#[test]
fn answers_each_click_with_the_item_or_slot_it_names() {
  assert_eq!(click(show, "Use"), [UiInventoryAction::Use { item: 13 }]);
  assert_eq!(click(show, "3"), [UiInventoryAction::SetQuick { slot: 3, item: 13 }]);
  assert_eq!(click(show, "x"), [UiInventoryAction::ClearQuick { slot: 2 }]);
  assert_eq!(click(show, "Close window"), [UiInventoryAction::Close]);
}
