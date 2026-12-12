use crate::console::devtools_console::DevtoolsConsole;
use crate::layer::devtools_build::DevtoolsBuild;
use crate::layer::devtools_layer::DevtoolsLayer;
use crate::menu_bar::devtools_menu::DevtoolsMenu;
use crate::menu_bar::devtools_menu_bar::DevtoolsMenuBar;
use crate::menu_bar::devtools_menu_bar_view::DevtoolsMenuBarView;
use crate::menu_bar::devtools_menu_item::DevtoolsMenuItem;
use crate::tests::fixtures::{DevtoolsHost, VIEW};

/// Index of the general menu, leftmost.
const GENERAL: usize = 0;

/// Index of the panels menu, after the general menu.
const PANELS: usize = 1;

/// Creates a menu bar with the general and panels menus, checking panels titled in `open`.
fn create_menu_bar(open: &[&str]) -> DevtoolsMenuBar {
  let mut menu_bar: DevtoolsMenuBar = DevtoolsMenuBar::default();
  let create_item = |title: &str, name: &str| {
    let is_open: bool = open.contains(&title);
    let state: &str = if is_open { "off" } else { "on" };

    DevtoolsMenuItem {
      is_checked: is_open,
      ..DevtoolsMenuItem::new(title, format!("panel {name} {state}"))
    }
  };

  menu_bar.set_menus(vec![
    DevtoolsMenu {
      title: String::from("General"),
      items: vec![
        DevtoolsMenuItem::new("Save settings", "save"),
        DevtoolsMenuItem::new("Quit", "quit"),
      ],
    },
    DevtoolsMenu {
      title: String::from("Panels"),
      items: vec![create_item("Graphics", "graphics"), create_item("A-Life", "alife")],
    },
  ]);

  menu_bar
}

/// Menu bar and console drawn top to bottom in their own context, so tests can query widget positions.
struct Drawer {
  context: egui::Context,
  menu_bar: DevtoolsMenuBar,
  console: DevtoolsConsole,
}

impl Drawer {
  fn new(menu_bar: DevtoolsMenuBar) -> Self {
    Self {
      context: egui::Context::default(),
      menu_bar,
      console: DevtoolsConsole::default(),
    }
  }

  /// Builds a frame with `events`, returning the painted shape count.
  fn draw(&mut self, events: Vec<egui::Event>) -> usize {
    let Self {
      context,
      menu_bar,
      console,
    } = self;
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, VIEW)),
      events,
      focused: true,
      ..egui::RawInput::default()
    };
    let mut output: egui::FullOutput = context.run_ui(input, |ui| {
      egui::Panel::top("devtools_console").exact_size(288.0).show(ui, |ui| {
        DevtoolsMenuBarView::show(ui, menu_bar);
        console.show(ui);
      });
    });

    output.textures_delta.clear();
    output.shapes.len()
  }

  /// Returns the clickable widgets in `order` layers as last laid out, in draw order per layer: menu buttons in the
  /// drawer layer, items in popups.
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

  /// Clicks `widget`'s centre within one build, as the bridge does, then builds again.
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

  /// Opens menu bar menu `index`.
  fn open_menu(&mut self, index: usize) {
    self.draw(Vec::new());
    self.draw(Vec::new());

    let menu: egui::WidgetRect = self.find_clickable(egui::Order::Background)[index];

    self.click(menu);
  }
}

#[test]
fn asks_the_line_of_an_item_clicked_and_closes_its_menu() {
  let mut drawer: Drawer = Drawer::new(create_menu_bar(&[]));

  drawer.open_menu(PANELS);

  let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

  assert_eq!(items.len(), 2, "the panels menu's two items");

  drawer.click(items[1]);

  assert_eq!(drawer.menu_bar.take_asked(), ["panel alife on"]);
  assert!(drawer.menu_bar.take_asked().is_empty(), "taken once");
  assert!(
    drawer.find_clickable(egui::Order::Foreground).is_empty(),
    "the menu closed"
  );
}

#[test]
fn asks_the_general_menus_lines_from_the_leftmost_menu() {
  let mut drawer: Drawer = Drawer::new(create_menu_bar(&[]));

  drawer.open_menu(GENERAL);

  let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

  assert_eq!(items.len(), 2, "save and quit");

  drawer.click(items[0]);

  assert_eq!(drawer.menu_bar.take_asked(), ["save"]);
}

#[test]
fn paints_a_check_before_an_open_panels_item() {
  let mut shut: Drawer = Drawer::new(create_menu_bar(&[]));
  let mut open: Drawer = Drawer::new(create_menu_bar(&["Graphics"]));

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
    let mut menu_bar: DevtoolsMenuBar = create_menu_bar(&[]);
    let mut menus: Vec<DevtoolsMenu> = menu_bar.get_menus().to_vec();

    menus[GENERAL].items[1].is_group_start = is_group_start;
    menu_bar.set_menus(menus);

    let mut drawer: Drawer = Drawer::new(menu_bar);

    drawer.open_menu(GENERAL);

    let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

    items[1].rect.top() - items[0].rect.bottom()
  };

  assert!(gap(true) > gap(false), "a line's room between save and quit");
}

#[test]
fn closes_a_menu_on_a_click_outside_it_asking_nothing() {
  let mut drawer: Drawer = Drawer::new(create_menu_bar(&[]));

  drawer.open_menu(PANELS);
  drawer.click_at(egui::pos2(900.0, 600.0));

  assert!(drawer.find_clickable(egui::Order::Foreground).is_empty());
  assert!(drawer.menu_bar.take_asked().is_empty());
}

#[test]
fn gives_the_console_line_the_keyboard_back_once_a_menu_closes() {
  let mut drawer: Drawer = Drawer::new(create_menu_bar(&[]));

  drawer.open_menu(PANELS);

  let items: Vec<egui::WidgetRect> = drawer.find_clickable(egui::Order::Foreground);

  drawer.click(items[0]);
  drawer.draw(vec![egui::Event::Text(String::from("status"))]);

  assert_eq!(drawer.console.take_typed().as_deref(), Some("status"));
}

/// Counts the vertices `layer` builds with `menu_bar` lent, in tools mode when `is_tools`, building twice because egui
/// lays out new areas unseen in their first frame.
fn count_vertices(
  host: &DevtoolsHost,
  layer: &mut DevtoolsLayer,
  menu_bar: &mut DevtoolsMenuBar,
  is_tools: bool,
) -> usize {
  host
    .draw(&mut DevtoolsBuild {
      menu_bar: Some(menu_bar),
      is_tools,
      ..DevtoolsBuild::of(layer)
    })
    .vertices
    .len()
}

#[test]
fn builds_the_bar_in_tools_mode_alone_not_with_the_drawer_alone() {
  let host: DevtoolsHost = DevtoolsHost::new();
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar(&[]);
  let mut empty: DevtoolsMenuBar = DevtoolsMenuBar::default();

  assert_eq!(
    count_vertices(&host, &mut layer, &mut menu_bar, false),
    count_vertices(&host, &mut layer, &mut empty, false)
  );

  layer.set_open(true);

  assert!(
    count_vertices(&host, &mut layer, &mut menu_bar, false)
      .abs_diff(count_vertices(&host, &mut layer, &mut empty, false))
      <= CURSOR,
    "the drawer alone shows no menu bar"
  );

  layer.set_open(false);

  assert!(count_vertices(&host, &mut layer, &mut menu_bar, true) > count_vertices(&host, &mut layer, &mut empty, true));
  assert!(
    layer.get_layout().menu_bar.is_some_and(|strip| strip.top() == 0.0),
    "a strip at the top"
  );
}

#[test]
fn closes_a_menu_open_in_the_bar_once_tools_mode_goes_off() {
  let host: DevtoolsHost = DevtoolsHost::new();
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar(&[]);
  let open: usize = count_vertices(&host, &mut layer, &mut menu_bar, true);

  // The menu bar's first menu button, in the strip's top left corner, inside its margin.
  host.click(
    &mut DevtoolsBuild {
      menu_bar: Some(&mut menu_bar),
      is_tools: true,
      ..DevtoolsBuild::of(&mut layer)
    },
    egui::pos2(20.0, 12.0),
  );

  let with_menu: usize = count_vertices(&host, &mut layer, &mut menu_bar, true);

  assert!(with_menu > open, "the menu opened under the strip");

  // The game turns it off, as Escape asks, and on again later with the pointer away: no menu shows.
  count_vertices(&host, &mut layer, &mut menu_bar, false);
  host.build(
    &mut DevtoolsBuild {
      menu_bar: Some(&mut menu_bar),
      is_tools: true,
      ..DevtoolsBuild::of(&mut layer)
    },
    vec![egui::Event::PointerMoved(egui::pos2(900.0, 600.0))],
  );

  assert_eq!(
    count_vertices(&host, &mut layer, &mut menu_bar, true),
    open,
    "on again, no menu shows"
  );
}

/// Vertices the blinking cursor adds or removes between builds.
const CURSOR: usize = 8;
