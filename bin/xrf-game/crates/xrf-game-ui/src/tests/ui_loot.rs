//! The loot window: put buttons on the player's side, take buttons and take all on the holder's, and what each click
//! answers.

use crate::loot::ui_loot::UiLoot;
use crate::loot::ui_loot_action::UiLootAction;
use crate::loot::ui_loot_item::UiLootItem;
use crate::loot::ui_loot_view::UiLootView;
use crate::tests::fixtures::{click, list_buttons};

fn item(id: u64, name: &str) -> UiLootItem {
  UiLootItem {
    id,
    name: String::from(name),
    weight: String::from("0.30 kg"),
    uses: None,
  }
}

/// Bread carried, and a rifle in a box.
fn loot() -> UiLoot {
  UiLoot {
    title: String::from("inventory_box"),
    weight: String::from("0.3 of 50.0 kg"),
    carried: vec![item(13, "bread")],
    searched: vec![item(12, "wpn_ak74")],
  }
}

fn show(ui: &egui::Ui) -> Vec<UiLootAction> {
  UiLootView::show(ui, &loot())
}

#[test]
fn shows_put_on_the_players_side_and_take_with_take_all_on_the_holders() {
  let mut buttons: Vec<String> = list_buttons(show);

  buttons.sort();

  assert_eq!(buttons, ["Close window", "Put", "Take", "Take all"]);
}

#[test]
fn offers_no_take_all_for_an_empty_holder() {
  let empty = |ui: &egui::Ui| {
    UiLootView::show(
      ui,
      &UiLoot {
        searched: Vec::new(),
        ..loot()
      },
    )
  };

  assert_eq!(list_buttons(empty), ["Close window", "Put"]);
}

#[test]
fn answers_each_click_with_the_item_it_names() {
  assert_eq!(click(show, "Take"), [UiLootAction::Take { item: 12 }]);
  assert_eq!(click(show, "Put"), [UiLootAction::Put { item: 13 }]);
  assert_eq!(click(show, "Take all"), [UiLootAction::TakeAll]);
  assert_eq!(click(show, "Close window"), [UiLootAction::Close]);
}
