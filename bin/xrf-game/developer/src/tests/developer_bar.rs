use std::time::Duration;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformPointer};

use crate::bar::developer_bar::DeveloperBar;
use crate::bar::developer_bar_view::DeveloperBarView;
use crate::bar::developer_menu::DeveloperMenu;
use crate::bar::developer_menu_item::DeveloperMenuItem;
use crate::console::developer_console::DeveloperConsole;
use crate::input::developer_keys::DeveloperKeys;
use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_view::DeveloperView;

const VIEW: DeveloperView = DeveloperView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

/// Where the bar's general menu stands, leftmost.
const GENERAL: usize = 0;

/// Where the bar's panels menu stands, after the general menu.
const PANELS: usize = 1;

/// A bar as the game fills one: the general menu, then the panels, those titled in `open` marked.
fn create_bar(open: &[&str]) -> DeveloperBar {
  let mut bar: DeveloperBar = DeveloperBar::default();
  let create_item = |title: &str, name: &str| {
    let is_open: bool = open.contains(&title);
    let state: &str = if is_open { "off" } else { "on" };

    DeveloperMenuItem {
      is_checked: is_open,
      ..DeveloperMenuItem::new(title, format!("panel {name} {state}"))
    }
  };

  bar.set_menus(vec![
    DeveloperMenu {
      title: String::from("General"),
      items: vec![
        DeveloperMenuItem::new("Save settings", "save"),
        DeveloperMenuItem::new("Quit", "quit"),
      ],
    },
    DeveloperMenu {
      title: String::from("Panels"),
      items: vec![create_item("Graphics", "graphics"), create_item("A-Life", "alife")],
    },
  ]);

  bar
}

/// The bar and the console as the drawer draws them, top to bottom, in a context of their own, so tests can ask egui
/// where their widgets stand.
struct Drawer {
  context: egui::Context,
  bar: DeveloperBar,
  console: DeveloperConsole,
}

impl Drawer {
  fn new(bar: DeveloperBar) -> Self {
    Self {
      context: egui::Context::default(),
      bar,
      console: DeveloperConsole::default(),
    }
  }

  /// Builds a frame with `events`, answering how many shapes it paints.
  fn draw(&mut self, events: Vec<egui::Event>) -> usize {
    let Self { context, bar, console } = self;
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(
        egui::Pos2::ZERO,
        egui::vec2(VIEW.width as f32, VIEW.height as f32),
      )),
      events,
      focused: true,
      ..egui::RawInput::default()
    };
    let mut output: egui::FullOutput = context.run_ui(input, |ui| {
      egui::Panel::top("developer_console").exact_size(288.0).show(ui, |ui| {
        DeveloperBarView::show(ui, bar);
        console.show(ui);
      });
    });

    output.textures_delta.clear();
    output.shapes.len()
  }

  /// The buttons in the layers of `order` as egui last laid them out, each layer's in the order drawn: the bar's menu
  /// buttons first in the drawer's, a menu's items in its popup's; layers in no set order.
  fn find_clickable(&self, order: egui::Order) -> Vec<egui::WidgetRect> {
    self.context.viewport(|viewport| {
      viewport
        .prev_pass
        .widgets
        .layers()
        .filter(|(layer, _)| layer.order == order)
        .flat_map(|(_, widgets)| widgets.iter().copied())
        .filter(|widget| widget.sense == egui::Sense::click())
        .collect()
    })
  }

  /// Clicks the middle of `widget`, pressed and released in one build as the bridge clicks, and builds once more.
  fn click(&mut self, widget: egui::WidgetRect) {
    self.click_at(widget.rect.center());
  }

  fn click_at(&mut self, pos: egui::Pos2) {
    let button = |pressed: bool| egui::Event::PointerButton {
      pos,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.draw(vec![egui::Event::PointerMoved(pos), button(true), button(false)]);
    self.draw(Vec::new());
  }

  /// Opens the bar's menu at `index`.
  fn open_menu(&mut self, index: usize) {
    self.draw(Vec::new());
    self.draw(Vec::new());

    let menu: egui::WidgetRect = self.find_clickable(egui::Order::Background)[index];

    self.click(menu);
  }
}

#[test]
fn asks_the_line_of_an_item_clicked_and_closes_its_menu() {
  let mut drawer: Drawer = Drawer::new(create_bar(&[]));

  drawer.open_menu(PANELS);

  let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

  assert_eq!(items.len(), 2, "the panels menu's two items");

  drawer.click(items[1]);

  assert_eq!(drawer.bar.take_asked(), ["panel alife on"]);
  assert!(drawer.bar.take_asked().is_empty(), "taken once");
  assert!(
    drawer.find_clickable(egui::Order::Foreground).is_empty(),
    "the menu closed"
  );
}

#[test]
fn asks_the_general_menus_lines_from_the_leftmost_menu() {
  let mut drawer: Drawer = Drawer::new(create_bar(&[]));

  drawer.open_menu(GENERAL);

  let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

  assert_eq!(items.len(), 2, "save and quit");

  drawer.click(items[0]);

  assert_eq!(drawer.bar.take_asked(), ["save"]);
}

#[test]
fn paints_a_check_before_an_open_panels_item() {
  let mut shut: Drawer = Drawer::new(create_bar(&[]));
  let mut open: Drawer = Drawer::new(create_bar(&["Graphics"]));

  shut.open_menu(PANELS);
  open.open_menu(PANELS);

  // The same menu but for the check and the marked item's backing; the pointer rests on the menu's button in both.
  assert!(
    open.draw(Vec::new()) > shut.draw(Vec::new()),
    "a check and a backing more"
  );
}

#[test]
fn draws_a_line_between_groups_of_a_menu_parting_their_items() {
  let gap = |is_group_start: bool| -> f32 {
    let mut bar: DeveloperBar = create_bar(&[]);
    let mut menus: Vec<DeveloperMenu> = bar.get_menus().to_vec();

    menus[GENERAL].items[1].is_group_start = is_group_start;
    bar.set_menus(menus);

    let mut drawer: Drawer = Drawer::new(bar);

    drawer.open_menu(GENERAL);

    let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

    items[1].rect.top() - items[0].rect.bottom()
  };

  assert!(gap(true) > gap(false), "a line's room between save and quit");
}

#[test]
fn closes_a_menu_on_a_click_outside_it_asking_nothing() {
  let mut drawer: Drawer = Drawer::new(create_bar(&[]));

  drawer.open_menu(PANELS);
  drawer.click_at(egui::pos2(900.0, 600.0));

  assert!(drawer.find_clickable(egui::Order::Foreground).is_empty());
  assert!(drawer.bar.take_asked().is_empty());
}

#[test]
fn gives_the_console_line_the_keyboard_back_once_a_menu_closes() {
  let mut drawer: Drawer = Drawer::new(create_bar(&[]));

  drawer.open_menu(PANELS);

  let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

  drawer.click(items[0]);
  drawer.draw(vec![egui::Event::Text(String::from("status"))]);

  assert_eq!(drawer.console.take_typed().as_deref(), Some("status"));
}

fn create_key(scancode: xrf_game_platform::PlatformScancode, is_down: bool) -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::Key {
      scancode,
      is_down,
      is_repeat: false,
    },
  }
}

/// The vertices of the triangles `layer` builds with `bar` lent, as many as it draws; built twice, as egui lays a new
/// area out unseen in its first frame.
fn count_vertices(layer: &mut DeveloperLayer, bar: &mut DeveloperBar) -> usize {
  let mut count: usize = 0;

  for _ in 0..2 {
    count = layer
      .build(DeveloperBuild {
        bar: Some(&mut *bar),
        ..DeveloperBuild::over(VIEW)
      })
      .layer
      .meshes
      .iter()
      .map(|mesh| mesh.vertices.len())
      .sum();
  }

  count
}

#[test]
fn builds_the_bar_in_tools_mode_alone_not_with_the_drawer_alone() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let mut bar: DeveloperBar = create_bar(&[]);
  let mut empty: DeveloperBar = DeveloperBar::default();

  assert_eq!(
    count_vertices(&mut layer, &mut bar),
    count_vertices(&mut layer, &mut empty)
  );

  layer.take(&create_key(DeveloperKeys::CONSOLE, true), VIEW);

  assert!(
    count_vertices(&mut layer, &mut bar).abs_diff(count_vertices(&mut layer, &mut empty)) <= CURSOR,
    "the drawer alone shows no bar"
  );

  layer.take(&create_key(DeveloperKeys::CLOSE, true), VIEW);
  layer.set_tools(true);

  assert!(count_vertices(&mut layer, &mut bar) > count_vertices(&mut layer, &mut empty));
  assert!(
    layer.get_room().bar.is_some_and(|strip| strip.top() == 0.0),
    "a strip at the top"
  );
}

#[test]
fn escape_leaves_tools_mode_with_a_menu_open_and_the_menu_with_it() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let mut bar: DeveloperBar = create_bar(&[]);

  layer.set_tools(true);

  let open: usize = count_vertices(&mut layer, &mut bar);
  // The bar's first menu button, in the strip's top left corner, inside its margin.
  let menu = |is_down: bool| PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down,
      x: 20.0,
      y: 12.0,
    },
  };

  layer.take(&menu(true), VIEW);
  layer.take(&menu(false), VIEW);

  let with_menu: usize = count_vertices(&mut layer, &mut bar);

  assert!(with_menu > open, "the menu opened under the strip");
  assert!(layer.take(&create_key(DeveloperKeys::CLOSE, true), VIEW));
  assert_eq!(
    layer.take_tools_asked(),
    Some(false),
    "a menu open keeps no key from the layer"
  );

  // The game turns it off as asked, and on again later: no menu shows.
  layer.set_tools(false);
  count_vertices(&mut layer, &mut bar);
  layer.set_tools(true);
  layer.take(
    &PlatformEvent {
      at: Duration::ZERO,
      kind: PlatformEventKind::MouseMoved {
        position: Some(PlatformPointer { x: 900.0, y: 600.0 }),
        dx: 0.0,
        dy: 0.0,
      },
    },
    VIEW,
  );

  let reopened: usize = count_vertices(&mut layer, &mut bar);

  assert_eq!(reopened, open, "on again, no menu shows");
}

/// The vertices the line's blinking cursor adds or takes between two builds.
const CURSOR: usize = 8;
