use std::time::Duration;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::input::devtools_keys::DevtoolsKeys;
use crate::layer::devtools_build::DevtoolsBuild;
use crate::layer::devtools_layer::DevtoolsLayer;
use crate::layer::devtools_view::DevtoolsView;
use crate::main_menu::devtools_main_menu::DevtoolsMainMenu;
use crate::main_menu::devtools_main_menu_item::DevtoolsMainMenuItem;
use crate::main_menu::devtools_main_menu_view::DevtoolsMainMenuView;

const VIEW: DevtoolsView = DevtoolsView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

/// Creates the menu with a Start and a Quit button, over a game when `is_over_game`.
fn create_menu(is_over_game: bool) -> DevtoolsMainMenu {
  let mut menu: DevtoolsMainMenu = DevtoolsMainMenu::default();

  menu.set_items(
    vec![
      DevtoolsMainMenuItem::new("Start", "start all"),
      DevtoolsMainMenuItem::new("Quit", "quit"),
    ],
    is_over_game,
  );

  menu
}

fn create_key(scancode: PlatformScancode) -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::Key {
      scancode,
      is_down: true,
      is_repeat: false,
    },
  }
}

/// Counts the vertices `layer` builds with `menu` lent, or none, building twice because egui lays out new areas unseen
/// in their first frame.
fn count_vertices(layer: &mut DevtoolsLayer, mut menu: Option<&mut DevtoolsMainMenu>) -> usize {
  let mut count: usize = 0;

  for _ in 0..2 {
    count = layer
      .build(DevtoolsBuild {
        main_menu: menu.as_deref_mut(),
        ..DevtoolsBuild::over(VIEW)
      })
      .ui_overlay
      .meshes
      .iter()
      .map(|mesh| mesh.vertices.len())
      .sum();
  }

  count
}

#[test]
fn holds_keyboard_and_mouse_while_the_menu_shows_and_escape_asks_it_closed_last() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let close = || create_key(DevtoolsKeys::CLOSE);

  layer.set_menu(true);

  assert!(layer.is_holding());
  assert!(
    layer.take(&create_key(PlatformScancode::from_name("W").expect("W")), VIEW),
    "kept from the game"
  );

  // The drawer shuts first, then tools mode is asked off, then the menu is asked closed.
  layer.take(&create_key(DevtoolsKeys::CONSOLE), VIEW);
  layer.set_tools(true);

  assert!(layer.take(&close(), VIEW));
  assert!(!layer.is_open());
  assert!(layer.take(&close(), VIEW));
  assert_eq!(layer.take_tools_asked(), Some(false));
  assert!(!layer.take_menu_close_asked());

  layer.set_tools(false);

  assert!(layer.take(&close(), VIEW));
  assert!(layer.take_menu_close_asked());
  assert!(!layer.take_menu_close_asked(), "taken once");
  assert!(layer.is_menu(), "the game closes it, as `menu off` does");

  layer.set_menu(false);

  assert!(!layer.is_holding());
  assert!(!layer.take(&close(), VIEW), "then Escape is the game's");
}

#[test]
fn builds_the_menu_while_lent_dims_a_game_under_it_and_hides_it_in_tools_mode() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let mut over_none: DevtoolsMainMenu = create_menu(false);
  let mut over_game: DevtoolsMainMenu = create_menu(true);
  let bare: usize = count_vertices(&mut layer, None);
  let shown: usize = count_vertices(&mut layer, Some(&mut over_none));

  assert!(shown > bare, "the menu's buttons");
  assert!(
    count_vertices(&mut layer, Some(&mut over_game)) > shown,
    "and the game dimmed under them"
  );

  layer.set_tools(true);

  let tools: usize = count_vertices(&mut layer, None);

  assert_eq!(
    count_vertices(&mut layer, Some(&mut over_game)),
    tools,
    "tools mode shows the level the menu covers"
  );
}

#[test]
fn asks_the_line_of_a_button_clicked() {
  let context: egui::Context = egui::Context::default();
  let mut menu: DevtoolsMainMenu = create_menu(false);
  let draw = |menu: &mut DevtoolsMainMenu, events: Vec<egui::Event>| {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(VIEW.width as f32, VIEW.height as f32),
      )),
      events,
      focused: true,
      ..egui::RawInput::default()
    };
    // The font atlas's upload is nobody's here: let go of it, as a renderer would take it.
    let mut output: egui::FullOutput = context.run_ui(input, |ui| DevtoolsMainMenuView::show(ui, menu));

    output.textures_delta.clear();
  };

  draw(&mut menu, Vec::new());
  draw(&mut menu, Vec::new());

  let buttons: Vec<egui::Rect> = context.viewport(|viewport| {
    viewport
      .prev_pass
      .widgets
      .layers()
      .filter(|(layer, _)| layer.order == egui::Order::Foreground)
      .flat_map(|(_, widgets)| widgets.iter().copied())
      .filter(|widget| widget.sense == egui::Sense::click())
      .map(|widget| widget.rect)
      .collect()
  });

  assert_eq!(buttons.len(), 2, "start and quit");
  assert!(buttons[0].bottom() <= buttons[1].top(), "in a column, start first");
  assert!((buttons[0].center().x - VIEW.width as f32 / 2.0).abs() < 1.0, "centred");

  let pos: egui::Pos2 = buttons[1].center();
  let button = |pressed: bool| egui::Event::PointerButton {
    pos,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  draw(
    &mut menu,
    vec![egui::Event::PointerMoved(pos), button(true), button(false)],
  );

  assert_eq!(menu.take_asked(), ["quit"]);
  assert!(menu.take_asked().is_empty(), "taken once");
}
