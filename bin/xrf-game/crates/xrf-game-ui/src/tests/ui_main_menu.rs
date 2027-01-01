use crate::main_menu::ui_main_menu::UiMainMenu;
use crate::main_menu::ui_main_menu_difficulty::UiMainMenuDifficulty;
use crate::main_menu::ui_main_menu_item::UiMainMenuItem;
use crate::main_menu::ui_main_menu_request::UiMainMenuRequest;
use crate::main_menu::ui_main_menu_view::UiMainMenuView;
use crate::tests::fixtures;

fn create_menu(is_over_game: bool) -> UiMainMenu {
  let mut menu: UiMainMenu = UiMainMenu::default();

  menu.set_items(
    vec![
      UiMainMenuItem::new("Start", "start"),
      UiMainMenuItem::saves("Saves"),
      UiMainMenuItem::new("Quit", "quit"),
    ],
    is_over_game,
  );

  menu
}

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

  // Each label is followed by its hinted line.
  assert_eq!(buttons, ["Quit quit", "Saves", "Start start"]);
  assert_eq!(
    fixtures::click(show, "Quit quit"),
    [UiMainMenuRequest::Line(String::from("quit"))]
  );
  assert_eq!(fixtures::click(show, "Saves"), [UiMainMenuRequest::Saves]);
  assert!(menu.borrow_mut().take_asked().is_empty(), "taken once");
}

#[test]
fn shows_a_difficulty_with_its_presets_and_values_and_asks_for_the_preset_clicked() {
  let buttons: usize = count_vertices(create_menu(false));
  let mut menu: UiMainMenu = create_menu(false);
  let difficulty = |values: &[&str]| UiMainMenuDifficulty {
    name: String::from("survival"),
    presets: vec![String::from("easy"), String::from("hard")],
    preset: String::from("easy"),
    values: values.iter().map(|value| String::from(*value)).collect(),
  };

  menu.set_difficulties(vec![difficulty(&[])]);

  let bare: usize = count_vertices(menu);
  let mut menu: UiMainMenu = create_menu(false);

  menu.set_difficulties(vec![difficulty(&["damage_dealt = 1.5"])]);

  let menu: std::cell::RefCell<UiMainMenu> = std::cell::RefCell::new(menu);

  assert!(bare > buttons, "the row under the buttons");
  assert_eq!(
    fixtures::click(
      |ui: &egui::Ui| {
        let mut menu = menu.borrow_mut();

        UiMainMenuView::show(ui, &mut menu);
        menu.take_asked()
      },
      "hard"
    ),
    [UiMainMenuRequest::Preset {
      difficulty: String::from("survival"),
      preset: String::from("hard"),
    }]
  );
  assert!(count_vertices(menu.into_inner()) > bare, "its values under the presets");
}

#[test]
fn shows_every_difficulty_whole_when_they_come_after_the_buttons() {
  let menu: std::cell::RefCell<UiMainMenu> = std::cell::RefCell::new(create_menu(false));
  let create_row = |name: &str, preset: &str| UiMainMenuDifficulty {
    name: String::from(name),
    presets: vec![String::from(preset)],
    preset: String::from(preset),
    values: vec![String::from("damage_dealt = 1"), String::from("death_loot = default")],
  };

  assert_eq!(
    fixtures::click(
      |ui: &egui::Ui| {
        let mut menu = menu.borrow_mut();

        // The first build has the buttons alone, as before the definitions are read.
        UiMainMenuView::show(ui, &mut menu);
        menu.set_difficulties(vec![
          create_row("gameplay", "stalker"),
          create_row("survival", "normal"),
        ]);
        menu.take_asked()
      },
      "normal"
    ),
    [UiMainMenuRequest::Preset {
      difficulty: String::from("survival"),
      preset: String::from("normal"),
    }],
    "a preset of the last row is in sight"
  );
}

#[test]
fn keeps_its_buttons_in_place_whatever_the_presets_picked_give() {
  let place = |view: egui::Vec2, start: &str, values: usize| {
    let mut menu: UiMainMenu = UiMainMenu::default();

    menu.set_items(
      vec![UiMainMenuItem::new("Start", start), UiMainMenuItem::new("Quit", "quit")],
      false,
    );
    menu.set_difficulties(vec![UiMainMenuDifficulty {
      name: String::from("survival"),
      presets: vec![String::from("easy"), String::from("hard")],
      preset: String::from("easy"),
      values: vec![String::from("damage_dealt = 1"); values],
    }]);

    let menu: std::cell::RefCell<UiMainMenu> = std::cell::RefCell::new(menu);

    fixtures::place(
      view,
      |ui: &egui::Ui| {
        let mut menu = menu.borrow_mut();

        UiMainMenuView::show(ui, &mut menu);
        menu.take_asked()
      },
      "Quit quit",
    )
  };
  let bare: egui::Pos2 = place(fixtures::VIEW, "start", 1);

  assert_eq!(
    place(
      fixtures::VIEW,
      "start difficulties=gameplay:master difficulties=my_mod.survival:brutal",
      1
    ),
    bare,
    "a long line is cut short"
  );
  assert_eq!(
    place(fixtures::VIEW, "start", 6),
    bare,
    "more values grow the menu down"
  );

  let short: egui::Vec2 = egui::vec2(1280.0, 360.0);

  assert_eq!(
    place(short, "start", 1),
    place(short, "start", 20),
    "and scroll at the view's edge"
  );
}
