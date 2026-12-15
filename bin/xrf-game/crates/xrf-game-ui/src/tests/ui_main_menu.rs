use crate::main_menu::ui_main_menu::UiMainMenu;
use crate::main_menu::ui_main_menu_ask::UiMainMenuAsk;
use crate::main_menu::ui_main_menu_item::UiMainMenuItem;
use crate::main_menu::ui_main_menu_view::UiMainMenuView;
use crate::tests::fixtures;

/// Creates the menu with a Start, a difficulty, a Saves and a Quit button, over a game when `is_over_game`.
fn create_menu(is_over_game: bool) -> UiMainMenu {
  let mut menu: UiMainMenu = UiMainMenu::default();

  menu.set_items(
    vec![
      UiMainMenuItem::new("Start", "start all"),
      UiMainMenuItem::difficulty("Difficulty: stalker"),
      UiMainMenuItem::saves("Saves"),
      UiMainMenuItem::new("Quit", "quit"),
    ],
    is_over_game,
  );

  menu
}

/// Counts the vertices the dim and the buttons of `menu` paint, as a host shows them.
fn count_vertices(mut menu: UiMainMenu) -> usize {
  fixtures::paint_with(|ui| {
    UiMainMenuView::dim(ui, &menu);
    UiMainMenuView::show(ui, &mut menu);
  })
  .len()
}

#[test]
fn shows_the_buttons_and_dims_a_game_under_them() {
  let bare: usize = count_vertices(UiMainMenu::default());
  let shown: usize = count_vertices(create_menu(false));

  assert_eq!(bare, 0, "no buttons, nothing");
  assert!(shown > bare, "the menu's buttons");
  assert!(
    count_vertices(create_menu(true)) > shown,
    "and the game dimmed under them"
  );
}

/// A button asks its line, hinted beside its label, the saves window or the next difficulty, hinting none.
#[test]
fn asks_what_a_button_clicked_asks() {
  let menu: std::cell::RefCell<UiMainMenu> = std::cell::RefCell::new(create_menu(false));
  let show = |ui: &egui::Ui| {
    let mut menu = menu.borrow_mut();

    UiMainMenuView::show(ui, &mut menu);
    menu.take_asked()
  };

  let mut buttons: Vec<String> = fixtures::list_buttons(show);

  buttons.sort();

  // Each label followed by the line it hints.
  assert_eq!(
    buttons,
    ["Difficulty: stalker", "Quit quit", "Saves", "Start start all"]
  );
  assert_eq!(
    fixtures::click(show, "Quit quit"),
    [UiMainMenuAsk::Line(String::from("quit"))]
  );
  assert_eq!(fixtures::click(show, "Saves"), [UiMainMenuAsk::Saves]);
  assert_eq!(
    fixtures::click(show, "Difficulty: stalker"),
    [UiMainMenuAsk::Difficulty]
  );
  assert!(menu.borrow_mut().take_asked().is_empty(), "taken once");
}
