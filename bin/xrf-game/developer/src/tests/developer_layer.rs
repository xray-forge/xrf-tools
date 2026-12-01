use std::time::{Duration, Instant};

use log::Level;
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode};
use xrf_renderer::RenderLayerVertex;

use crate::bar::developer_bar::DeveloperBar;
use crate::bar::developer_menu::DeveloperMenu;
use crate::bar::developer_menu_item::DeveloperMenuItem;
use crate::console::developer_entry::DeveloperEntry;
use crate::console::developer_entry_kind::DeveloperEntryKind;
use crate::console::developer_suggestion::DeveloperSuggestion;
use crate::input::developer_keys::DeveloperKeys;
use crate::layer::developer_build::DeveloperBuild;
use crate::layer::developer_build_times::DeveloperBuildTimes;
use crate::layer::developer_frame::DeveloperFrame;
use crate::layer::developer_layer::DeveloperLayer;
use crate::layer::developer_loading::DeveloperLoading;
use crate::layer::developer_room::DeveloperRoom;
use crate::layer::developer_toast::DeveloperToast;
use crate::layer::developer_view::DeveloperView;
use crate::layer::developer_view_click::DeveloperViewClick;
use crate::panel::alife::developer_alife_panel::DeveloperAlifePanel;
use crate::panel::developer_panel::DeveloperPanel;

const VIEW: DeveloperView = DeveloperView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

fn create_key(scancode: PlatformScancode, is_down: bool, is_repeat: bool) -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::Key {
      scancode,
      is_down,
      is_repeat,
    },
  }
}

fn create_move() -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::MouseMoved {
      position: Some(PlatformPointer { x: 10.0, y: 20.0 }),
      dx: 1.0,
      dy: 1.0,
    },
  }
}

#[test]
fn console_key_toggles_on_press_only() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  assert!(layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW));
  assert!(layer.is_open());
  assert!(layer.take(&create_key(DeveloperKeys::CONSOLE, true, true), VIEW));
  assert!(layer.take(&create_key(DeveloperKeys::CONSOLE, false, false), VIEW));
  assert!(layer.is_open());
  assert!(layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW));
  assert!(!layer.is_open());
}

#[test]
fn escape_closes_the_open_console_only() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  assert!(!layer.take(&create_key(DeveloperKeys::CLOSE, true, false), VIEW));

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&create_key(DeveloperKeys::CLOSE, true, false), VIEW));
  assert!(!layer.is_open());
}

#[test]
fn modifier_held_before_opening_still_counts() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.take(&create_key(PlatformScancode(229), true, false), VIEW);
  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  assert_eq!(layer.get_modifiers(), egui::Modifiers::SHIFT);

  layer.take(&create_key(PlatformScancode(229), false, false), VIEW);

  assert_eq!(layer.get_modifiers(), egui::Modifiers::NONE);
}

#[test]
fn console_drawer_opens_at_its_height_and_stays_there() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  // The drawer is all the layer draws without readouts: its lowest vertex is its bottom edge.
  let bottoms: Vec<f32> = (0..6)
    .map(|_| {
      layer
        .build(DeveloperBuild::over(VIEW))
        .layer
        .meshes
        .iter()
        .flat_map(|mesh| mesh.vertices.iter().map(|vertex| vertex.position[1]))
        .fold(0.0, f32::max)
    })
    .collect();
  let expected: f32 = VIEW.height as f32 * 0.4;

  assert!(
    bottoms.iter().all(|bottom| (bottom - expected).abs() <= 2.0),
    "the drawer's bottom moved: {bottoms:?}, expected {expected}"
  );
}

#[test]
fn closed_layer_leaves_input_to_the_game() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  assert!(!layer.take(&create_key(PlatformScancode(26), true, false), VIEW));
  assert!(!layer.take(&create_move(), VIEW));
}

#[test]
fn open_layer_keeps_input_from_the_game() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&create_key(PlatformScancode(26), true, false), VIEW));
  assert!(layer.take(&create_move(), VIEW));
}

/// Presses `scancode` with Control held, as a copy or a paste is pressed.
fn press_with_control(layer: &mut DeveloperLayer, scancode: PlatformScancode) {
  layer.take(&create_key(CONTROL, true, false), VIEW);
  layer.take(&create_key(scancode, true, false), VIEW);
  layer.take(&create_key(scancode, false, false), VIEW);
  layer.take(&create_key(CONTROL, false, false), VIEW);
}

/// The left Control key, and C, V and A, by their scancodes.
const CONTROL: PlatformScancode = PlatformScancode(224);
const KEY_C: PlatformScancode = PlatformScancode(6);
const KEY_V: PlatformScancode = PlatformScancode(25);
const KEY_A: PlatformScancode = PlatformScancode(4);

/// The layer with its console open over the rows a record, a line entered and its answer.
fn create_open_console() -> DeveloperLayer {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.get_console_mut().push(DeveloperEntry {
    kind: DeveloperEntryKind::Log {
      level: Level::Warn,
      target: String::from("xrf_game::config"),
    },
    text: String::from("a key is missing"),
  });
  layer.get_console_mut().push(DeveloperEntry {
    kind: DeveloperEntryKind::Echo,
    text: String::from("status"),
  });
  layer.get_console_mut().push(DeveloperEntry {
    kind: DeveloperEntryKind::Answer,
    text: String::from("Tick 980"),
  });
  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);
  layer.build(DeveloperBuild::over(VIEW));

  layer
}

#[test]
fn copies_the_rows_that_show_where_no_field_has_a_selection() {
  let mut layer: DeveloperLayer = create_open_console();

  assert_eq!(layer.take_copied(), None, "nothing is copied unasked");

  press_with_control(&mut layer, KEY_C);
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(
    layer.take_copied().as_deref(),
    Some("WARN  a key is missing\n> status\nTick 980")
  );
  assert_eq!(layer.take_copied(), None, "taken once");
}

#[test]
fn copies_a_fields_selection_over_the_rows() {
  let mut layer: DeveloperLayer = create_open_console();

  layer.paste(String::from("noclip"));
  layer.build(DeveloperBuild::over(VIEW));
  press_with_control(&mut layer, KEY_A);
  layer.build(DeveloperBuild::over(VIEW));
  press_with_control(&mut layer, KEY_C);
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(layer.take_copied().as_deref(), Some("noclip"));
}

#[test]
fn asks_for_the_clipboard_on_a_paste_only_and_types_what_it_is_handed() {
  let mut layer: DeveloperLayer = create_open_console();

  assert!(!layer.take_paste_asked());

  press_with_control(&mut layer, KEY_V);

  assert!(layer.take_paste_asked());
  assert!(!layer.take_paste_asked(), "asked once");

  layer.paste(String::from("alife_status"));
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(layer.get_console_mut().take_typed().as_deref(), Some("alife_status"));
}

/// A left click at `x`, `y` of the window as the bridge clicks: the pointer moved there, pressed and released between
/// two builds.
fn click(layer: &mut DeveloperLayer, x: f32, y: f32) {
  click_in(layer, VIEW, x, y);
}

/// A left click at `x`, `y` of `view`'s own coordinates, as `click`.
fn click_in(layer: &mut DeveloperLayer, view: DeveloperView, x: f32, y: f32) {
  let button = |is_down: bool| PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down,
      x,
      y,
    },
  };

  layer.take(
    &PlatformEvent {
      at: Duration::ZERO,
      kind: PlatformEventKind::MouseMoved {
        position: Some(PlatformPointer { x, y }),
        dx: 0.0,
        dy: 0.0,
      },
    },
    view,
  );
  layer.take(&button(true), view);
  layer.take(&button(false), view);
}

/// The layer with its drawer open, built until egui has laid out what it draws.
fn create_open_drawer() -> DeveloperLayer {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);
  layer.build(DeveloperBuild::over(VIEW));
  layer.build(DeveloperBuild::over(VIEW));

  layer
}

#[test]
fn keeps_a_click_on_the_view_below_the_drawer_in_points_once() {
  let mut layer: DeveloperLayer = create_open_drawer();

  click(&mut layer, 640.0, 600.0);
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), Some(DeveloperViewClick { x: 640.0, y: 600.0 }));
  assert_eq!(layer.take_view_click(), None, "taken once");

  // A window whose own coordinates are half its device pixels reports the click in twice as many points.
  click_in(
    &mut layer,
    DeveloperView {
      pixel_density: 2.0,
      ..VIEW
    },
    300.0,
    250.0,
  );
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), Some(DeveloperViewClick { x: 600.0, y: 500.0 }));
}

#[test]
fn keeps_no_click_on_the_drawer_or_a_panel() {
  let mut layer: DeveloperLayer = create_open_drawer();
  let mut alife: DeveloperAlifePanel = DeveloperAlifePanel::default();
  let mut build = |layer: &mut DeveloperLayer| {
    layer.build(DeveloperBuild {
      panels: vec![&mut alife as &mut dyn DeveloperPanel],
      ..DeveloperBuild::over(VIEW)
    });
  };

  build(&mut layer);
  build(&mut layer);

  // The drawer fills the top 40% of the window, the panel the right of the room below it.
  click(&mut layer, 640.0, 100.0);
  build(&mut layer);
  click(&mut layer, 1100.0, 330.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), None);

  click(&mut layer, 200.0, 600.0);
  build(&mut layer);

  assert_eq!(
    layer.take_view_click(),
    Some(DeveloperViewClick { x: 200.0, y: 600.0 }),
    "the view left of the panel"
  );
}

#[test]
fn keeps_no_click_while_the_drawer_is_shut_or_a_load_shows() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.build(DeveloperBuild::over(VIEW));
  click(&mut layer, 640.0, 600.0);
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), None, "shut, the click is the game's");

  let mut layer: DeveloperLayer = create_open_drawer();
  let loading: DeveloperLoading = DeveloperLoading {
    title: String::from("Zaton"),
    progress: 0.5,
    detail: String::from("sectors"),
  };
  let build = |layer: &mut DeveloperLayer| {
    layer.build(DeveloperBuild {
      loading: Some(&loading),
      ..DeveloperBuild::over(VIEW)
    });
  };

  build(&mut layer);
  click(&mut layer, 640.0, 600.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), None, "nothing is picked during a load");
}

#[test]
fn keeps_no_click_that_closes_a_menu() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let mut bar: DeveloperBar = DeveloperBar::default();

  layer.set_tools(true);

  bar.set_menus(vec![DeveloperMenu {
    title: String::from("General"),
    items: vec![DeveloperMenuItem::new("Quit", "quit")],
  }]);

  let mut build = |layer: &mut DeveloperLayer| {
    layer.build(DeveloperBuild {
      bar: Some(&mut bar),
      ..DeveloperBuild::over(VIEW)
    });
  };

  build(&mut layer);
  build(&mut layer);
  // The bar's menu button, in the strip's top left corner, inside its margin.
  click(&mut layer, 20.0, 12.0);
  build(&mut layer);
  click(&mut layer, 640.0, 600.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), None, "the click closed the menu");

  // egui forgets the closed menu a build later, as many builds pass between two clicks of a hand.
  build(&mut layer);
  click(&mut layer, 640.0, 600.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), Some(DeveloperViewClick { x: 640.0, y: 600.0 }));
}

/// Every vertex `layer` draws over the view alone, built twice, as egui lays a new area out unseen in its first frame.
fn draw(layer: &mut DeveloperLayer) -> Vec<RenderLayerVertex> {
  layer.build(DeveloperBuild::over(VIEW));
  layer
    .build(DeveloperBuild::over(VIEW))
    .layer
    .meshes
    .into_iter()
    .flat_map(|mesh| mesh.vertices)
    .collect()
}

fn create_text(text: &str) -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::Text {
      text: String::from(text),
    },
  }
}

#[test]
fn holds_the_keyboard_and_the_mouse_while_the_drawer_is_open_or_tools_mode_is_on() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let forward = || create_key(PlatformScancode(26), true, false);

  assert!(!layer.is_holding());
  assert!(!layer.take(&forward(), VIEW), "neither on: the game's");

  layer.set_tools(true);

  assert!(layer.is_holding() && !layer.is_open());
  assert!(
    layer.take(&forward(), VIEW),
    "tools mode keeps a movement key from the game"
  );
  assert!(layer.take(&create_move(), VIEW));

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);
  layer.set_tools(false);

  assert!(layer.is_holding(), "the drawer alone still holds");
  assert!(layer.take(&forward(), VIEW));

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  assert!(!layer.is_holding());
  assert!(!layer.take(&forward(), VIEW), "both off: the game's again");
}

#[test]
fn types_nowhere_in_tools_mode_with_the_drawer_shut() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.set_tools(true);
  draw(&mut layer);

  assert!(layer.take(&create_text("w"), VIEW), "kept from the game");

  draw(&mut layer);
  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);
  draw(&mut layer);

  assert_eq!(
    layer.get_console_mut().take_typed(),
    None,
    "nothing reached the console's line"
  );
}

#[test]
fn asks_tools_mode_by_its_key_and_escape_shuts_the_drawer_before_leaving_tools_mode() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let close = || create_key(DeveloperKeys::CLOSE, true, false);

  assert!(layer.take(&create_key(DeveloperKeys::TOOLS, true, false), VIEW));
  assert_eq!(layer.take_tools_asked(), Some(true));
  assert!(!layer.is_tools(), "the game sets it, as `tools on` does");
  assert!(layer.take(&create_key(DeveloperKeys::TOOLS, true, true), VIEW));
  assert_eq!(layer.take_tools_asked(), None, "a repeat asks nothing");

  layer.set_tools(true);
  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&close(), VIEW));
  assert!(!layer.is_open());
  assert_eq!(layer.take_tools_asked(), None, "the drawer shuts first");
  assert!(layer.take(&close(), VIEW));
  assert_eq!(layer.take_tools_asked(), Some(false), "then tools mode is asked off");
  assert!(layer.take(&create_key(DeveloperKeys::TOOLS, true, false), VIEW));
  assert_eq!(layer.take_tools_asked(), Some(false), "its key switches it off too");

  layer.set_tools(false);

  assert!(!layer.take(&close(), VIEW), "then Escape is the game's");
  assert_eq!(layer.take_tools_asked(), None);
}

#[test]
fn asks_the_pause_switched_by_its_key_whatever_holds_the_keyboard() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let pause = |is_down: bool, is_repeat: bool| create_key(DeveloperKeys::PAUSE, is_down, is_repeat);

  assert!(layer.take(&pause(true, false), VIEW), "kept from the game");
  assert!(layer.take_pause_asked());
  assert!(!layer.take_pause_asked(), "taken once");
  assert!(layer.take(&pause(true, true), VIEW));
  assert!(layer.take(&pause(false, false), VIEW));
  assert!(!layer.take_pause_asked(), "a repeat and a release ask nothing");

  // With the drawer open, and in tools mode, the key asks the same and types nothing.
  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&pause(true, false), VIEW));
  assert!(layer.take_pause_asked());

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);
  layer.set_tools(true);

  assert!(layer.take(&pause(true, false), VIEW));
  assert!(layer.take_pause_asked());
}

#[test]
fn lays_the_bar_the_drawer_and_the_room_out_from_the_top() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.set_tools(true);
  draw(&mut layer);

  let room: DeveloperRoom = layer.get_room();
  let strip: egui::Rect = room.bar.expect("the bar's strip");

  assert_eq!(strip.top(), 0.0);
  assert_eq!(room.drawer, None);
  assert_eq!(room.free.top(), strip.bottom(), "the room starts under the strip");
  assert_eq!(room.free.bottom(), VIEW.height as f32);

  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);
  draw(&mut layer);

  let room: DeveloperRoom = layer.get_room();
  let drawer: egui::Rect = room.drawer.expect("the drawer");

  assert_eq!(drawer.top(), strip.bottom(), "the drawer opens under the strip");
  assert!(
    (drawer.height() - VIEW.height as f32 * 0.4).abs() <= 2.0,
    "its share of the window: {drawer:?}"
  );
  assert_eq!(room.free.top(), drawer.bottom(), "the room starts under both");
}

#[test]
fn lays_the_panels_room_between_the_readouts() {
  let frame: [String; 2] = [String::from("60 fps"), String::from("Tick 1")];
  let camera: [String; 3] = [
    String::from("Position 1 2 3"),
    String::from("Direction 0 0 1"),
    String::from("Level zaton"),
  ];
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let build = |layer: &mut DeveloperLayer| -> DeveloperRoom {
    // egui sizes a new area on its first pass, where it stands from the next.
    for _ in 0..2 {
      layer.build(DeveloperBuild {
        frame: &frame,
        camera: &camera,
        ..DeveloperBuild::over(VIEW)
      });
    }

    layer.get_room()
  };

  draw(&mut layer);

  let room: DeveloperRoom = layer.get_room();

  assert_eq!((room.frame, room.camera), (None, None));
  assert_eq!(room.panels, room.free, "no readout, no room taken");

  for (is_tools, is_open) in [(false, false), (true, false), (true, true)] {
    layer.set_tools(is_tools);

    if is_open {
      layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);
    }

    let room: DeveloperRoom = build(&mut layer);
    let top: egui::Rect = room.frame.expect("the frame readout");
    let bottom: egui::Rect = room.camera.expect("the camera readout");

    assert!(
      room.free.contains_rect(top) && room.free.contains_rect(bottom),
      "{room:?}"
    );
    assert_eq!(room.panels.top(), top.bottom(), "under the frame readout: {room:?}");
    assert_eq!(room.panels.bottom(), bottom.top(), "over the camera readout: {room:?}");
    assert_eq!(room.panels.x_range(), room.free.x_range(), "the room's full width");
  }
}

#[test]
fn opens_the_consoles_suggestions_over_its_field_inside_the_drawer_clear_of_the_frame_readout() {
  let frame: [String; 3] = [
    String::from("60 fps · 16.6 ms"),
    String::from("3840×2160 · TAA"),
    String::from("Tick 1"),
  ];
  // More than the popup lists at once, as a prefix as short as `r` offers.
  let suggestions: Vec<DeveloperSuggestion> = (0..40)
    .map(|index| DeveloperSuggestion {
      text: format!("render.setting_{index}"),
      hint: String::from("a whole number"),
      line: format!("render.setting_{index} "),
    })
    .collect();
  let near_4k: DeveloperView = DeveloperView {
    width: 3840,
    height: 2066,
    scale: 1.5,
    pixel_density: 1.5,
  };
  let short: DeveloperView = DeveloperView {
    width: 800,
    height: 400,
    scale: 1.0,
    pixel_density: 1.0,
  };

  for view in [VIEW, near_4k, short] {
    for is_tools in [false, true] {
      let mut layer: DeveloperLayer = DeveloperLayer::default();

      layer.set_tools(is_tools);
      layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), view);
      layer.get_console_mut().suggest(suggestions.clone());

      // egui sizes a new area on its first pass, where it stands from the next.
      for _ in 0..3 {
        layer.build(DeveloperBuild {
          frame: &frame,
          ..DeveloperBuild::over(view)
        });
      }

      let room: DeveloperRoom = layer.get_room();
      let popup: egui::Rect = room.suggestions.expect("the suggestions' popup");
      let drawer: egui::Rect = room.drawer.expect("the drawer");
      let readout: egui::Rect = room.frame.expect("the frame readout");
      let case: String = format!("{view:?}, tools {is_tools}: {room:?}");

      assert!(popup.height() > 0.0, "{case}");
      assert!(!popup.intersects(readout), "clear of the frame readout: {case}");
      assert!(
        popup.top() >= drawer.top() && popup.bottom() <= drawer.bottom() - 8.0,
        "over the field, inside the drawer: {case}"
      );
    }
  }

  // Shut, the drawer lists none.
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.get_console_mut().suggest(suggestions);
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(layer.get_room().suggestions, None);
}

#[test]
fn stands_a_notice_beside_the_frame_readout_clear_of_the_readouts_and_the_panels_room_while_one_is_given() {
  let warn: [u8; 4] = egui::Visuals::dark().warn_fg_color.to_array();
  let frame: [String; 4] = [
    String::from("60 fps · 16.6 ms"),
    String::from("3840×2160 · TAA"),
    String::from("Tick 1"),
    String::from("09:00 · w_clear1"),
  ];
  let camera: [String; 2] = [String::from("x 1.0 y 2.0 z 3.0"), String::from("h 0.0° p 0.0°")];
  let notice: &str = "Window input is off: this window's keyboard and mouse play nothing. The agent driving the game \
    gives them back with the console's window_input on; closing the window quits the game.";
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let build = |layer: &mut DeveloperLayer, view: DeveloperView, notice: Option<&str>| -> Vec<RenderLayerVertex> {
    // egui sizes a new area on its first pass, where it stands from the next.
    layer.build(DeveloperBuild {
      frame: &frame,
      camera: &camera,
      notice,
      ..DeveloperBuild::over(view)
    });
    layer
      .build(DeveloperBuild {
        frame: &frame,
        camera: &camera,
        notice,
        ..DeveloperBuild::over(view)
      })
      .layer
      .meshes
      .into_iter()
      .flat_map(|mesh| mesh.vertices)
      .collect()
  };
  let narrow: DeveloperView = DeveloperView {
    width: 640,
    height: 720,
    ..VIEW
  };

  for view in [VIEW, narrow] {
    for (is_tools, is_open) in [(false, false), (true, false), (true, true)] {
      layer.set_tools(is_tools);

      if is_open != layer.is_open() {
        layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), view);
      }

      let vertices: Vec<RenderLayerVertex> = build(&mut layer, view, Some(notice));
      let room: DeveloperRoom = layer.get_room();
      let shown: egui::Rect = room.notice.expect("the notice");
      let top: egui::Rect = room.frame.expect("the frame readout");
      let bottom: egui::Rect = room.camera.expect("the camera readout");

      assert!(
        vertices.iter().any(|vertex| vertex.color == warn),
        "in the warning colour"
      );
      assert!(
        room.free.contains_rect(shown),
        "inside the room, under the bar and the drawer: {room:?}"
      );
      assert!(shown.left() >= top.right(), "beside the frame readout: {room:?}");
      assert!(!shown.intersects(bottom), "clear of the camera readout: {room:?}");
      assert!(
        room.panels.top() >= shown.bottom(),
        "the panels' room starts under it: {room:?}"
      );
      assert!(
        room.panels.top() >= top.bottom(),
        "and under the frame readout: {room:?}"
      );
      assert_eq!(room.panels.bottom(), bottom.top(), "over the camera readout: {room:?}");
    }

    // Gone with the game's word for it: the room is laid out as before.
    let vertices: Vec<RenderLayerVertex> = build(&mut layer, view, None);
    let room: DeveloperRoom = layer.get_room();

    assert_eq!(room.notice, None);
    assert!(
      !vertices.iter().any(|vertex| vertex.color == warn),
      "nothing in the warning colour"
    );
    assert_eq!(room.panels.top(), room.frame.expect("the frame readout").bottom());
  }
}

#[test]
fn stands_the_notice_over_the_load_view() {
  let loading: DeveloperLoading = DeveloperLoading {
    title: String::from("Loading zaton"),
    detail: String::from("Reading the level"),
    progress: 0.5,
  };
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  for _ in 0..2 {
    layer.build(DeveloperBuild {
      loading: Some(&loading),
      notice: Some("Window input is off"),
      ..DeveloperBuild::over(VIEW)
    });
  }

  let room: DeveloperRoom = layer.get_room();

  assert!(
    room.notice.is_some_and(|notice| room.free.contains_rect(notice)),
    "{room:?}"
  );
}

#[test]
fn a_move_naming_no_place_leaves_the_pointer_where_it_was() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let mut bar: DeveloperBar = DeveloperBar::default();

  layer.set_tools(true);
  bar.set_menus(vec![DeveloperMenu {
    title: String::from("General"),
    items: vec![DeveloperMenuItem::new("Quit", "quit")],
  }]);

  // Every vertex drawn once the layer took a move to `position`, built twice so egui lays out what it took.
  let mut move_to = |layer: &mut DeveloperLayer, position: Option<PlatformPointer>| -> Vec<RenderLayerVertex> {
    layer.take(
      &PlatformEvent {
        at: Duration::ZERO,
        kind: PlatformEventKind::MouseMoved {
          position,
          dx: 3.0,
          dy: -2.0,
        },
      },
      VIEW,
    );
    layer.build(DeveloperBuild {
      bar: Some(&mut bar),
      ..DeveloperBuild::over(VIEW)
    });
    layer
      .build(DeveloperBuild {
        bar: Some(&mut bar),
        ..DeveloperBuild::over(VIEW)
      })
      .layer
      .meshes
      .into_iter()
      .flat_map(|mesh| mesh.vertices)
      .collect()
  };

  let away: Vec<RenderLayerVertex> = move_to(&mut layer, Some(PlatformPointer { x: 640.0, y: 600.0 }));
  // The bar's menu button, in the strip's top left corner, inside its margin.
  let over: Vec<RenderLayerVertex> = move_to(&mut layer, Some(PlatformPointer { x: 20.0, y: 12.0 }));

  assert_ne!(over, away, "the pointer over the menu button lights it");
  assert_eq!(
    move_to(&mut layer, None),
    over,
    "a turn naming no place leaves the pointer over the button, not at the window's corner"
  );
  assert_eq!(
    move_to(&mut layer, Some(PlatformPointer { x: 640.0, y: 600.0 })),
    away,
    "a move naming one places it"
  );
}

#[test]
fn keeps_a_click_on_the_view_in_tools_mode_with_the_drawer_shut() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  layer.set_tools(true);
  draw(&mut layer);
  click(&mut layer, 640.0, 600.0);
  layer.build(DeveloperBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), Some(DeveloperViewClick { x: 640.0, y: 600.0 }));
}

#[test]
fn shows_a_toast_while_the_drawer_is_shut_a_failure_in_the_error_colour_until_its_time() {
  let error: [u8; 4] = egui::Visuals::dark().error_fg_color.to_array();
  let is_error = |vertices: &[RenderLayerVertex]| vertices.iter().any(|vertex| vertex.color == error);
  let toast = |is_failed: bool, at: Instant| DeveloperToast {
    line: String::from("render.texture_lod = 2"),
    is_failed,
    at,
  };
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let plain: usize = draw(&mut layer).len();

  layer.toast(toast(false, Instant::now()));

  let shown: Vec<RenderLayerVertex> = draw(&mut layer);

  assert!(shown.len() > plain, "{} over {plain}", shown.len());
  assert!(!is_error(&shown));

  layer.toast(toast(true, Instant::now()));

  assert!(is_error(&draw(&mut layer)), "a failure in the error colour");

  // Past its time it is gone, by the build alone.
  let old: Instant = Instant::now()
    .checked_sub(DeveloperToast::LIFE + Duration::from_secs(1))
    .expect("a clock this far on");

  layer.toast(toast(false, old));

  assert_eq!(draw(&mut layer).len(), plain);

  // None while the drawer shows the answer in its log; opening it lets a toast shown go.
  layer.toast(toast(true, Instant::now()));
  layer.take(&create_key(DeveloperKeys::CONSOLE, true, false), VIEW);

  assert!(!is_error(&draw(&mut layer)));

  layer.toast(toast(true, Instant::now()));

  assert!(!is_error(&draw(&mut layer)), "none is taken while it is open");
}

#[test]
fn frames_send_the_font_atlas_first_then_meshes() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();
  let readout: [String; 1] = [String::from("Tick 1")];
  let first: DeveloperFrame = layer.build(DeveloperBuild {
    frame: &readout,
    ..DeveloperBuild::over(VIEW)
  });

  assert!(!first.textures.set.is_empty());

  // egui sizes a new area on its first pass without drawing it.
  let frame: DeveloperFrame = layer.build(DeveloperBuild {
    frame: &readout,
    ..DeveloperBuild::over(VIEW)
  });

  assert!(!frame.layer.meshes.is_empty());
  assert!(
    frame
      .layer
      .meshes
      .iter()
      .all(|mesh| mesh.indices.iter().all(|index| (*index as usize) < mesh.vertices.len()))
  );
}

#[test]
fn times_each_build_by_its_run_and_its_tessellation_and_nothing_before_the_first() {
  let mut layer: DeveloperLayer = DeveloperLayer::default();

  assert_eq!(layer.get_build_times(), DeveloperBuildTimes::default());

  let readout: [String; 1] = [String::from("Tick 1")];
  let began: Instant = Instant::now();

  drop(layer.build(DeveloperBuild {
    frame: &readout,
    ..DeveloperBuild::over(VIEW)
  }));

  let took: Duration = began.elapsed();
  let times: DeveloperBuildTimes = layer.get_build_times();

  // The first build lays the font atlas out, so its run takes some time on any machine.
  assert!(times.run > Duration::ZERO, "{times:?}");
  assert!(times.run + times.tessellation <= took, "{times:?} within {took:?}");
}
