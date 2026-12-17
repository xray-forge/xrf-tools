//! The inventory window: its buttons by what each item allows, and what a click on each answers.

use crate::inventory::ui_inventory::UiInventory;
use crate::inventory::ui_inventory_action::UiInventoryAction;
use crate::inventory::ui_inventory_item::UiInventoryItem;
use crate::inventory::ui_inventory_quick::UiInventoryQuick;
use crate::inventory::ui_inventory_view::UiInventoryView;
use crate::item::ui_item_picture::UiItemPicture;
use crate::item::ui_item_picture_view::UiItemPictureView;
use crate::tests::fixtures::{click, list_buttons, list_labels};

/// A rifle in its slot and bread of two uses in the ruck, named in quick slot 2.
fn inventory() -> UiInventory {
  let item = |id: u64, name: &str, uses: Option<&str>| UiInventoryItem {
    id,
    name: String::from(name),
    section: String::from(name),
    // One drawn while its picture decodes, one with none.
    picture: uses.map(|_| UiItemPicture {
      cells: [1, 1],
      uri: None,
    }),
    place: String::from("ruck"),
    weight: String::from("0.30 kg"),
    uses: uses.map(String::from),
    details: Vec::new(),
    is_usable: uses.is_some(),
    is_droppable: true,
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
fn shows_use_and_quick_slot_buttons_for_eatables_alone_drop_for_each_and_emptying_for_named_slots() {
  let mut buttons: Vec<String> = list_buttons(show);

  buttons.sort();

  assert_eq!(
    buttons,
    ["1", "2", "3", "4", "Close window", "Drop", "Drop", "Use", "x"],
    "one use and four quick slot buttons for the bread, one emptying button for slot 2"
  );
}

#[test]
fn offers_no_drop_for_an_item_that_may_not_be_dropped() {
  let kept = |ui: &egui::Ui| {
    let mut inventory: UiInventory = inventory();

    inventory.items.truncate(1);
    inventory.items[0].is_droppable = false;

    UiInventoryView::show(ui, &inventory)
  };
  let mut buttons: Vec<String> = list_buttons(kept);

  buttons.sort();

  assert_eq!(buttons, ["Close window", "x"]);
}

#[test]
fn answers_each_click_with_the_item_section_or_slot_it_names() {
  assert_eq!(click(show, "Use"), [UiInventoryAction::Use { item: 13 }]);
  assert_eq!(
    click(show, "3"),
    [UiInventoryAction::SetQuick {
      slot: 3,
      section: String::from("bread")
    }]
  );
  assert_eq!(click(show, "x"), [UiInventoryAction::ClearQuick { slot: 2 }]);
  assert_eq!(click(show, "Close window"), [UiInventoryAction::Close]);
}

#[test]
fn names_an_item_once_where_its_name_is_its_section() {
  let mut labels: Vec<String> = list_labels(show);

  labels.retain(|label| label == "wpn_ak74");

  assert_eq!(
    labels,
    ["wpn_ak74"],
    "an untranslated item's section is not shown again under it"
  );
}

#[test]
fn sizes_a_picture_by_its_cells_whatever_its_pixels() {
  let picture = |cells: [u32; 2]| UiItemPicture { cells, uri: None };
  let room: egui::Vec2 = egui::vec2(120.0, 48.0);

  assert_eq!(
    UiItemPictureView::get_size(&picture([1, 1]), 24.0, room),
    egui::vec2(24.0, 24.0)
  );
  assert_eq!(
    UiItemPictureView::get_size(&picture([5, 2]), 24.0, room),
    egui::vec2(120.0, 48.0)
  );
  // Six cells across would be 144 points: shrunk to the room's 120, its shape kept.
  assert_eq!(
    UiItemPictureView::get_size(&picture([6, 1]), 24.0, room),
    egui::vec2(120.0, 20.0)
  );
  assert_eq!(
    UiItemPictureView::get_size(&picture([0, 1]), 24.0, room),
    egui::Vec2::ZERO
  );
}
