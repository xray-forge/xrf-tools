use std::cell::RefCell;

use crate::saves::ui_saves::UiSaves;
use crate::saves::ui_saves_action::UiSavesAction;
use crate::saves::ui_saves_row::UiSavesRow;
use crate::saves::ui_saves_view::UiSavesView;
use crate::tests::fixtures;

/// Creates the window listing one save that reads, offering saving when `can_save`.
fn create_saves(can_save: bool) -> RefCell<UiSaves> {
  let mut saves: UiSaves = UiSaves::default();

  saves.set_rows(vec![UiSavesRow::new("quicksave_1", "zaton, 09:01, 2 min ago", true)]);
  saves.set_can_save(can_save);

  RefCell::new(saves)
}

/// Shows `saves` and takes what this build asked.
fn show(saves: &RefCell<UiSaves>) -> impl Fn(&egui::Ui) -> Vec<UiSavesAction> + '_ {
  |ui: &egui::Ui| {
    let mut saves = saves.borrow_mut();

    UiSavesView::show(ui, &mut saves);
    saves.take_asked()
  }
}

/// A save is loaded by its row's button, and Back leaves the window.
#[test]
fn loads_a_save_listed_and_goes_back() {
  let saves: RefCell<UiSaves> = create_saves(true);

  assert_eq!(
    fixtures::click(show(&saves), "Load"),
    [UiSavesAction::Load(String::from("quicksave_1"))]
  );
  assert_eq!(fixtures::click(show(&saves), "Back"), [UiSavesAction::Back]);
}

/// A deletion asks its confirm in the row first; No cancels it, Yes asks it.
#[test]
fn deletes_a_save_only_once_confirmed() {
  let saves: RefCell<UiSaves> = create_saves(true);

  assert!(fixtures::click(show(&saves), "Delete").is_empty(), "the confirm first");
  assert_eq!(saves.borrow().get_deleting(), Some("quicksave_1"));
  assert!(fixtures::click(show(&saves), "No").is_empty());
  assert_eq!(saves.borrow().get_deleting(), None);

  saves.borrow_mut().set_deleting(Some(String::from("quicksave_1")));

  assert_eq!(
    fixtures::click(show(&saves), "Yes"),
    [UiSavesAction::Delete(String::from("quicksave_1"))]
  );
  assert_eq!(saves.borrow().get_deleting(), None);
}

/// A new save takes the name typed, trimmed, only while a game is played; a listing dropping a save drops its
/// confirm.
#[test]
fn saves_under_the_name_typed_while_a_game_is_played() {
  let saves: RefCell<UiSaves> = create_saves(true);

  saves.borrow_mut().get_name_mut().push_str("  before the bridge ");

  assert_eq!(
    fixtures::click(show(&saves), "Save"),
    [UiSavesAction::Save(String::from("before the bridge"))]
  );

  let idle: RefCell<UiSaves> = create_saves(false);

  idle.borrow_mut().get_name_mut().push_str("anything");

  assert!(fixtures::click(show(&idle), "Save").is_empty(), "no game to save");

  idle.borrow_mut().set_deleting(Some(String::from("quicksave_1")));
  idle.borrow_mut().set_rows(Vec::new());

  assert_eq!(idle.borrow().get_deleting(), None);
}
