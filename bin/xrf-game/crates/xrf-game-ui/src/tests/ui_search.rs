//! Buttons of the search window and the actions they return.

use crate::search::ui_search::UiSearch;
use crate::search::ui_search_action::UiSearchAction;
use crate::search::ui_search_item::UiSearchItem;
use crate::search::ui_search_view::UiSearchView;
use crate::tests::fixtures::{click, list_buttons};

fn item(id: u64, name: &str) -> UiSearchItem {
  UiSearchItem {
    id,
    name: String::from(name),
    weight: String::from("0.30 kg"),
    uses: None,
    contents: None,
    is_movable: true,
  }
}

fn search() -> UiSearch {
  UiSearch {
    title: String::from("inventory_box"),
    weight: String::from("0.3 of 50.0 kg"),
    carried: vec![item(13, "bread")],
    searched: vec![item(12, "wpn_ak74")],
  }
}

fn show(ui: &egui::Ui) -> Vec<UiSearchAction> {
  UiSearchView::show(ui, &search())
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
    UiSearchView::show(
      ui,
      &UiSearch {
        searched: Vec::new(),
        ..search()
      },
    )
  };

  let mut buttons: Vec<String> = list_buttons(empty);

  buttons.sort();

  assert_eq!(buttons, ["Close window", "Put"]);
}

#[test]
fn offers_no_button_for_an_item_that_may_not_change_sides() {
  let kept = |ui: &egui::Ui| {
    UiSearchView::show(
      ui,
      &UiSearch {
        carried: vec![UiSearchItem {
          is_movable: false,
          ..item(13, "quest_statue")
        }],
        ..search()
      },
    )
  };
  let mut buttons: Vec<String> = list_buttons(kept);

  buttons.sort();

  assert_eq!(buttons, ["Close window", "Take", "Take all"]);
}

#[test]
fn opens_a_bag_of_either_side_by_the_number_of_items_in_it() {
  let bags = |ui: &egui::Ui| {
    let bag = |id: u64, contents: usize| UiSearchItem {
      contents: Some(contents),
      ..item(id, "bag")
    };

    UiSearchView::show(
      ui,
      &UiSearch {
        carried: vec![bag(13, 0)],
        searched: vec![bag(12, 3)],
        ..search()
      },
    )
  };

  assert_eq!(click(bags, "Open (0)"), [UiSearchAction::Open { item: 13 }]);
  assert_eq!(click(bags, "Open (3)"), [UiSearchAction::Open { item: 12 }]);
}

#[test]
fn answers_each_click_with_the_item_it_names() {
  assert_eq!(click(show, "Take"), [UiSearchAction::Take { item: 12 }]);
  assert_eq!(click(show, "Put"), [UiSearchAction::Put { item: 13 }]);
  assert_eq!(click(show, "Take all"), [UiSearchAction::TakeAll]);
  assert_eq!(click(show, "Close window"), [UiSearchAction::Close]);
}
