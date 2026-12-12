use std::time::{Duration, Instant};

use log::Level;
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode};
use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::console::devtools_entry::DevtoolsEntry;
use crate::console::devtools_entry_kind::DevtoolsEntryKind;
use crate::console::devtools_suggestion::DevtoolsSuggestion;
use crate::input::devtools_keys::DevtoolsKeys;
use crate::layer::devtools_build::DevtoolsBuild;
use crate::layer::devtools_build_times::DevtoolsBuildTimes;
use crate::layer::devtools_frame::DevtoolsFrame;
use crate::layer::devtools_layer::DevtoolsLayer;
use crate::layer::devtools_loading::DevtoolsLoading;
use crate::layer::devtools_toast::DevtoolsToast;
use crate::layer::devtools_view::DevtoolsView;
use crate::layer::devtools_view_click::DevtoolsViewClick;
use crate::layer::devtools_work_area::DevtoolsWorkArea;
use crate::menu_bar::devtools_menu::DevtoolsMenu;
use crate::menu_bar::devtools_menu_bar::DevtoolsMenuBar;
use crate::menu_bar::devtools_menu_item::DevtoolsMenuItem;
use crate::panel::alife::devtools_alife_panel::DevtoolsAlifePanel;
use crate::panel::devtools_panel::DevtoolsPanel;

const VIEW: DevtoolsView = DevtoolsView {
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
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  assert!(layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW));
  assert!(layer.is_open());
  assert!(layer.take(&create_key(DevtoolsKeys::CONSOLE, true, true), VIEW));
  assert!(layer.take(&create_key(DevtoolsKeys::CONSOLE, false, false), VIEW));
  assert!(layer.is_open());
  assert!(layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW));
  assert!(!layer.is_open());
}

#[test]
fn escape_closes_the_open_console_only() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  assert!(!layer.take(&create_key(DevtoolsKeys::CLOSE, true, false), VIEW));

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&create_key(DevtoolsKeys::CLOSE, true, false), VIEW));
  assert!(!layer.is_open());
}

#[test]
fn modifier_held_before_opening_still_counts() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.take(&create_key(PlatformScancode(229), true, false), VIEW);
  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  assert_eq!(layer.get_modifiers(), egui::Modifiers::SHIFT);

  layer.take(&create_key(PlatformScancode(229), false, false), VIEW);

  assert_eq!(layer.get_modifiers(), egui::Modifiers::NONE);
}

#[test]
fn console_drawer_opens_at_its_height_and_stays_there() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  // The drawer is all the layer draws without readouts: its lowest vertex is its bottom edge.
  let bottoms: Vec<f32> = (0..6)
    .map(|_| {
      layer
        .build(DevtoolsBuild::over(VIEW))
        .ui_overlay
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
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  assert!(!layer.take(&create_key(PlatformScancode(26), true, false), VIEW));
  assert!(!layer.take(&create_move(), VIEW));
}

#[test]
fn open_layer_keeps_input_from_the_game() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&create_key(PlatformScancode(26), true, false), VIEW));
  assert!(layer.take(&create_move(), VIEW));
}

/// Presses `scancode` with Control held, as for copy or paste.
fn press_with_control(layer: &mut DevtoolsLayer, scancode: PlatformScancode) {
  layer.take(&create_key(CONTROL, true, false), VIEW);
  layer.take(&create_key(scancode, true, false), VIEW);
  layer.take(&create_key(scancode, false, false), VIEW);
  layer.take(&create_key(CONTROL, false, false), VIEW);
}

/// Left Control scancode; C, V and A follow.
const CONTROL: PlatformScancode = PlatformScancode(224);
const KEY_C: PlatformScancode = PlatformScancode(6);
const KEY_V: PlatformScancode = PlatformScancode(25);
const KEY_A: PlatformScancode = PlatformScancode(4);

/// Creates the layer with the console open over a record, an entered line and its answer.
fn create_open_console() -> DevtoolsLayer {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.get_console_mut().push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Log {
      level: Level::Warn,
      target: String::from("xrf_game::config"),
    },
    text: String::from("a key is missing"),
  });
  layer.get_console_mut().push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Echo,
    text: String::from("status"),
  });
  layer.get_console_mut().push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Answer,
    text: String::from("Tick 980"),
  });
  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);
  layer.build(DevtoolsBuild::over(VIEW));

  layer
}

#[test]
fn copies_the_rows_that_show_where_no_field_has_a_selection() {
  let mut layer: DevtoolsLayer = create_open_console();

  assert_eq!(layer.take_copied(), None, "nothing is copied unasked");

  press_with_control(&mut layer, KEY_C);
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(
    layer.take_copied().as_deref(),
    Some("WARN  a key is missing\n> status\nTick 980")
  );
  assert_eq!(layer.take_copied(), None, "taken once");
}

#[test]
fn copies_a_fields_selection_over_the_rows() {
  let mut layer: DevtoolsLayer = create_open_console();

  layer.paste(String::from("noclip"));
  layer.build(DevtoolsBuild::over(VIEW));
  press_with_control(&mut layer, KEY_A);
  layer.build(DevtoolsBuild::over(VIEW));
  press_with_control(&mut layer, KEY_C);
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(layer.take_copied().as_deref(), Some("noclip"));
}

#[test]
fn asks_for_the_clipboard_on_a_paste_only_and_types_what_it_is_handed() {
  let mut layer: DevtoolsLayer = create_open_console();

  assert!(!layer.take_paste_asked());

  press_with_control(&mut layer, KEY_V);

  assert!(layer.take_paste_asked());
  assert!(!layer.take_paste_asked(), "asked once");

  layer.paste(String::from("alife_status"));
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(layer.get_console_mut().take_typed().as_deref(), Some("alife_status"));
}

/// Left-clicks window position `x`, `y` as the bridge does: moves there, then presses and releases between two builds.
fn click(layer: &mut DevtoolsLayer, x: f32, y: f32) {
  click_in(layer, VIEW, x, y);
}

/// Left-clicks `view` coordinates `x`, `y`, as `click` does.
fn click_in(layer: &mut DevtoolsLayer, view: DevtoolsView, x: f32, y: f32) {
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

/// Creates the layer with the drawer open, built until egui has laid it out.
fn create_open_drawer() -> DevtoolsLayer {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);
  layer.build(DevtoolsBuild::over(VIEW));
  layer.build(DevtoolsBuild::over(VIEW));

  layer
}

#[test]
fn keeps_a_click_on_the_view_below_the_drawer_in_points_once() {
  let mut layer: DevtoolsLayer = create_open_drawer();

  click(&mut layer, 640.0, 600.0);
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), Some(DevtoolsViewClick { x: 640.0, y: 600.0 }));
  assert_eq!(layer.take_view_click(), None, "taken once");

  // A window whose own coordinates are half its device pixels reports the click in twice as many points.
  click_in(
    &mut layer,
    DevtoolsView {
      pixel_density: 2.0,
      ..VIEW
    },
    300.0,
    250.0,
  );
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), Some(DevtoolsViewClick { x: 600.0, y: 500.0 }));
}

#[test]
fn keeps_no_click_on_the_drawer_or_a_panel() {
  let mut layer: DevtoolsLayer = create_open_drawer();
  let mut alife: DevtoolsAlifePanel = DevtoolsAlifePanel::default();
  let mut build = |layer: &mut DevtoolsLayer| {
    layer.build(DevtoolsBuild {
      panels: vec![&mut alife as &mut dyn DevtoolsPanel],
      ..DevtoolsBuild::over(VIEW)
    });
  };

  build(&mut layer);
  build(&mut layer);

  // The drawer fills the top 40% of the window, the panel the right of the work area below it.
  click(&mut layer, 640.0, 100.0);
  build(&mut layer);
  click(&mut layer, 1100.0, 330.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), None);

  click(&mut layer, 200.0, 600.0);
  build(&mut layer);

  assert_eq!(
    layer.take_view_click(),
    Some(DevtoolsViewClick { x: 200.0, y: 600.0 }),
    "the view left of the panel"
  );
}

#[test]
fn keeps_no_click_while_the_drawer_is_shut_or_a_load_shows() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.build(DevtoolsBuild::over(VIEW));
  click(&mut layer, 640.0, 600.0);
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), None, "shut, the click is the game's");

  let mut layer: DevtoolsLayer = create_open_drawer();
  let loading: DevtoolsLoading = DevtoolsLoading {
    title: String::from("Zaton"),
    progress: 0.5,
    detail: String::from("sectors"),
  };
  let build = |layer: &mut DevtoolsLayer| {
    layer.build(DevtoolsBuild {
      loading: Some(&loading),
      ..DevtoolsBuild::over(VIEW)
    });
  };

  build(&mut layer);
  click(&mut layer, 640.0, 600.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), None, "nothing is picked during a load");
}

#[test]
fn keeps_no_click_that_closes_a_menu() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let mut menu_bar: DevtoolsMenuBar = DevtoolsMenuBar::default();

  layer.set_tools(true);

  menu_bar.set_menus(vec![DevtoolsMenu {
    title: String::from("General"),
    items: vec![DevtoolsMenuItem::new("Quit", "quit")],
  }]);

  let mut build = |layer: &mut DevtoolsLayer| {
    layer.build(DevtoolsBuild {
      menu_bar: Some(&mut menu_bar),
      ..DevtoolsBuild::over(VIEW)
    });
  };

  build(&mut layer);
  build(&mut layer);
  // The menu bar's menu button, in the strip's top left corner, inside its margin.
  click(&mut layer, 20.0, 12.0);
  build(&mut layer);
  click(&mut layer, 640.0, 600.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), None, "the click closed the menu");

  // egui forgets the closed menu a build later, as many builds pass between two clicks of a hand.
  build(&mut layer);
  click(&mut layer, 640.0, 600.0);
  build(&mut layer);

  assert_eq!(layer.take_view_click(), Some(DevtoolsViewClick { x: 640.0, y: 600.0 }));
}

/// Returns every vertex `layer` draws over the bare view, building twice because egui lays out new areas unseen at
/// first.
fn draw(layer: &mut DevtoolsLayer) -> Vec<RenderUiOverlayVertex> {
  layer.build(DevtoolsBuild::over(VIEW));
  layer
    .build(DevtoolsBuild::over(VIEW))
    .ui_overlay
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
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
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

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);
  layer.set_tools(false);

  assert!(layer.is_holding(), "the drawer alone still holds");
  assert!(layer.take(&forward(), VIEW));

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  assert!(!layer.is_holding());
  assert!(!layer.take(&forward(), VIEW), "both off: the game's again");
}

#[test]
fn types_nowhere_in_tools_mode_with_the_drawer_shut() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.set_tools(true);
  draw(&mut layer);

  assert!(layer.take(&create_text("w"), VIEW), "kept from the game");

  draw(&mut layer);
  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);
  draw(&mut layer);

  assert_eq!(
    layer.get_console_mut().take_typed(),
    None,
    "nothing reached the console's line"
  );
}

#[test]
fn asks_tools_mode_by_its_key_and_escape_shuts_the_drawer_before_leaving_tools_mode() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let close = || create_key(DevtoolsKeys::CLOSE, true, false);

  assert!(layer.take(&create_key(DevtoolsKeys::TOOLS, true, false), VIEW));
  assert_eq!(layer.take_tools_asked(), Some(true));
  assert!(!layer.is_tools(), "the game sets it, as `tools on` does");
  assert!(layer.take(&create_key(DevtoolsKeys::TOOLS, true, true), VIEW));
  assert_eq!(layer.take_tools_asked(), None, "a repeat asks nothing");

  layer.set_tools(true);
  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&close(), VIEW));
  assert!(!layer.is_open());
  assert_eq!(layer.take_tools_asked(), None, "the drawer shuts first");
  assert!(layer.take(&close(), VIEW));
  assert_eq!(layer.take_tools_asked(), Some(false), "then tools mode is asked off");
  assert!(layer.take(&create_key(DevtoolsKeys::TOOLS, true, false), VIEW));
  assert_eq!(layer.take_tools_asked(), Some(false), "its key switches it off too");

  layer.set_tools(false);

  assert!(!layer.take(&close(), VIEW), "then Escape is the game's");
  assert_eq!(layer.take_tools_asked(), None);
}

#[test]
fn asks_the_pause_switched_by_its_key_whatever_holds_the_keyboard() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let pause = |is_down: bool, is_repeat: bool| create_key(DevtoolsKeys::PAUSE, is_down, is_repeat);

  assert!(layer.take(&pause(true, false), VIEW), "kept from the game");
  assert!(layer.take_pause_asked());
  assert!(!layer.take_pause_asked(), "taken once");
  assert!(layer.take(&pause(true, true), VIEW));
  assert!(layer.take(&pause(false, false), VIEW));
  assert!(!layer.take_pause_asked(), "a repeat and a release ask nothing");

  // With the drawer open, and in tools mode, the key asks the same and types nothing.
  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  assert!(layer.take(&pause(true, false), VIEW));
  assert!(layer.take_pause_asked());

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);
  layer.set_tools(true);

  assert!(layer.take(&pause(true, false), VIEW));
  assert!(layer.take_pause_asked());
}

#[test]
fn lays_the_bar_the_drawer_and_the_room_out_from_the_top() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.set_tools(true);
  draw(&mut layer);

  let work_area: DevtoolsWorkArea = layer.get_work_area();
  let strip: egui::Rect = work_area.menu_bar.expect("the menu bar's strip");

  assert_eq!(strip.top(), 0.0);
  assert_eq!(work_area.drawer, None);
  assert_eq!(
    work_area.free.top(),
    strip.bottom(),
    "the work area starts under the strip"
  );
  assert_eq!(work_area.free.bottom(), VIEW.height as f32);

  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);
  draw(&mut layer);

  let work_area: DevtoolsWorkArea = layer.get_work_area();
  let drawer: egui::Rect = work_area.drawer.expect("the drawer");

  assert_eq!(drawer.top(), strip.bottom(), "the drawer opens under the strip");
  assert!(
    (drawer.height() - VIEW.height as f32 * 0.4).abs() <= 2.0,
    "its share of the window: {drawer:?}"
  );
  assert_eq!(work_area.free.top(), drawer.bottom(), "the work area starts under both");
}

#[test]
fn lays_the_panels_room_between_the_readouts() {
  let frame: [String; 2] = [String::from("60 fps"), String::from("Tick 1")];
  let camera: [String; 3] = [
    String::from("Position 1 2 3"),
    String::from("Direction 0 0 1"),
    String::from("Level zaton"),
  ];
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let build = |layer: &mut DevtoolsLayer| -> DevtoolsWorkArea {
    // egui sizes a new area on its first pass, where it stands from the next.
    for _ in 0..2 {
      layer.build(DevtoolsBuild {
        frame: &frame,
        camera: &camera,
        ..DevtoolsBuild::over(VIEW)
      });
    }

    layer.get_work_area()
  };

  draw(&mut layer);

  let work_area: DevtoolsWorkArea = layer.get_work_area();

  assert_eq!((work_area.frame, work_area.camera), (None, None));
  assert_eq!(work_area.panels, work_area.free, "no readout, no work area taken");

  for (is_tools, is_open) in [(false, false), (true, false), (true, true)] {
    layer.set_tools(is_tools);

    if is_open {
      layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);
    }

    let work_area: DevtoolsWorkArea = build(&mut layer);
    let top: egui::Rect = work_area.frame.expect("the frame readout");
    let bottom: egui::Rect = work_area.camera.expect("the camera readout");

    assert!(
      work_area.free.contains_rect(top) && work_area.free.contains_rect(bottom),
      "{work_area:?}"
    );
    assert_eq!(
      work_area.panels.top(),
      top.bottom(),
      "under the frame readout: {work_area:?}"
    );
    assert_eq!(
      work_area.panels.bottom(),
      bottom.top(),
      "over the camera readout: {work_area:?}"
    );
    assert_eq!(
      work_area.panels.x_range(),
      work_area.free.x_range(),
      "the work area's full width"
    );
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
  let suggestions: Vec<DevtoolsSuggestion> = (0..40)
    .map(|index| DevtoolsSuggestion {
      text: format!("render.setting_{index}"),
      hint: String::from("a whole number"),
      line: format!("render.setting_{index} "),
    })
    .collect();
  let near_4k: DevtoolsView = DevtoolsView {
    width: 3840,
    height: 2066,
    scale: 1.5,
    pixel_density: 1.5,
  };
  let short: DevtoolsView = DevtoolsView {
    width: 800,
    height: 400,
    scale: 1.0,
    pixel_density: 1.0,
  };

  for view in [VIEW, near_4k, short] {
    for is_tools in [false, true] {
      let mut layer: DevtoolsLayer = DevtoolsLayer::default();

      layer.set_tools(is_tools);
      layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), view);
      layer.get_console_mut().suggest(suggestions.clone());

      // egui sizes a new area on its first pass, where it stands from the next.
      for _ in 0..3 {
        layer.build(DevtoolsBuild {
          frame: &frame,
          ..DevtoolsBuild::over(view)
        });
      }

      let work_area: DevtoolsWorkArea = layer.get_work_area();
      let popup: egui::Rect = work_area.suggestions.expect("the suggestions' popup");
      let drawer: egui::Rect = work_area.drawer.expect("the drawer");
      let readout: egui::Rect = work_area.frame.expect("the frame readout");
      let case: String = format!("{view:?}, tools {is_tools}: {work_area:?}");

      assert!(popup.height() > 0.0, "{case}");
      assert!(!popup.intersects(readout), "clear of the frame readout: {case}");
      assert!(
        popup.top() >= drawer.top() && popup.bottom() <= drawer.bottom() - 8.0,
        "over the field, inside the drawer: {case}"
      );
    }
  }

  // Shut, the drawer lists none.
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.get_console_mut().suggest(suggestions);
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(layer.get_work_area().suggestions, None);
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
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let build = |layer: &mut DevtoolsLayer, view: DevtoolsView, notice: Option<&str>| -> Vec<RenderUiOverlayVertex> {
    // egui sizes a new area on its first pass, where it stands from the next.
    layer.build(DevtoolsBuild {
      frame: &frame,
      camera: &camera,
      notice,
      ..DevtoolsBuild::over(view)
    });
    layer
      .build(DevtoolsBuild {
        frame: &frame,
        camera: &camera,
        notice,
        ..DevtoolsBuild::over(view)
      })
      .ui_overlay
      .meshes
      .into_iter()
      .flat_map(|mesh| mesh.vertices)
      .collect()
  };
  let narrow: DevtoolsView = DevtoolsView {
    width: 640,
    height: 720,
    ..VIEW
  };

  for view in [VIEW, narrow] {
    for (is_tools, is_open) in [(false, false), (true, false), (true, true)] {
      layer.set_tools(is_tools);

      if is_open != layer.is_open() {
        layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), view);
      }

      let vertices: Vec<RenderUiOverlayVertex> = build(&mut layer, view, Some(notice));
      let work_area: DevtoolsWorkArea = layer.get_work_area();
      let shown: egui::Rect = work_area.notice.expect("the notice");
      let top: egui::Rect = work_area.frame.expect("the frame readout");
      let bottom: egui::Rect = work_area.camera.expect("the camera readout");

      assert!(
        vertices.iter().any(|vertex| vertex.color == warn),
        "in the warning colour"
      );
      assert!(
        work_area.free.contains_rect(shown),
        "inside the work area, under the menu bar and the drawer: {work_area:?}"
      );
      assert!(shown.left() >= top.right(), "beside the frame readout: {work_area:?}");
      assert!(!shown.intersects(bottom), "clear of the camera readout: {work_area:?}");
      assert!(
        work_area.panels.top() >= shown.bottom(),
        "the panels' work area starts under it: {work_area:?}"
      );
      assert!(
        work_area.panels.top() >= top.bottom(),
        "and under the frame readout: {work_area:?}"
      );
      assert_eq!(
        work_area.panels.bottom(),
        bottom.top(),
        "over the camera readout: {work_area:?}"
      );
    }

    // Gone with the game's word for it: the work area is laid out as before.
    let vertices: Vec<RenderUiOverlayVertex> = build(&mut layer, view, None);
    let work_area: DevtoolsWorkArea = layer.get_work_area();

    assert_eq!(work_area.notice, None);
    assert!(
      !vertices.iter().any(|vertex| vertex.color == warn),
      "nothing in the warning colour"
    );
    assert_eq!(
      work_area.panels.top(),
      work_area.frame.expect("the frame readout").bottom()
    );
  }
}

#[test]
fn stands_the_paused_banner_at_the_screens_centre_at_every_size_and_scale_while_paused() {
  let frame: [String; 2] = [String::from("60 fps · 16.6 ms"), String::from("Tick 1")];
  let camera: [String; 1] = [String::from("x 1.0 y 2.0 z 3.0")];
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let mut build = |view: DevtoolsView, is_paused: bool| -> DevtoolsWorkArea {
    // egui sizes a new area on its first pass, where it stands from the next.
    for _ in 0..2 {
      layer.build(DevtoolsBuild {
        frame: &frame,
        camera: &camera,
        notice: Some("Window input is off"),
        is_paused,
        ..DevtoolsBuild::over(view)
      });
    }

    layer.get_work_area()
  };
  let views: [DevtoolsView; 3] = [
    VIEW,
    DevtoolsView {
      width: 640,
      height: 720,
      ..VIEW
    },
    DevtoolsView {
      width: 3840,
      height: 2160,
      scale: 2.0,
      ..VIEW
    },
  ];

  for view in views {
    let work_area: DevtoolsWorkArea = build(view, true);
    let shown: egui::Rect = work_area.pause.expect("the banner");
    let scale: f32 = view.get_scale();
    let centre: egui::Pos2 = egui::pos2(view.width as f32 / scale / 2.0, view.height as f32 / scale / 2.0);

    assert!(shown.width() > 0.0, "drawn: {work_area:?}");
    assert!(
      shown.center().distance(centre) < 1.0,
      "at the screen's centre {centre:?}: {work_area:?}"
    );
  }

  assert_eq!(build(VIEW, false).pause, None, "gone once the game plays");
}

#[test]
fn stands_the_notice_over_the_load_view() {
  let loading: DevtoolsLoading = DevtoolsLoading {
    title: String::from("Loading zaton"),
    detail: String::from("Reading the level"),
    progress: 0.5,
  };
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  for _ in 0..2 {
    layer.build(DevtoolsBuild {
      loading: Some(&loading),
      notice: Some("Window input is off"),
      ..DevtoolsBuild::over(VIEW)
    });
  }

  let work_area: DevtoolsWorkArea = layer.get_work_area();

  assert!(
    work_area
      .notice
      .is_some_and(|notice| work_area.free.contains_rect(notice)),
    "{work_area:?}"
  );
}

#[test]
fn a_move_naming_no_place_leaves_the_pointer_where_it_was() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let mut menu_bar: DevtoolsMenuBar = DevtoolsMenuBar::default();

  layer.set_tools(true);
  menu_bar.set_menus(vec![DevtoolsMenu {
    title: String::from("General"),
    items: vec![DevtoolsMenuItem::new("Quit", "quit")],
  }]);

  // Every vertex drawn once the layer took a move to `position`, built twice so egui lays out what it took.
  let mut move_to = |layer: &mut DevtoolsLayer, position: Option<PlatformPointer>| -> Vec<RenderUiOverlayVertex> {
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
    layer.build(DevtoolsBuild {
      menu_bar: Some(&mut menu_bar),
      ..DevtoolsBuild::over(VIEW)
    });
    layer
      .build(DevtoolsBuild {
        menu_bar: Some(&mut menu_bar),
        ..DevtoolsBuild::over(VIEW)
      })
      .ui_overlay
      .meshes
      .into_iter()
      .flat_map(|mesh| mesh.vertices)
      .collect()
  };

  let away: Vec<RenderUiOverlayVertex> = move_to(&mut layer, Some(PlatformPointer { x: 640.0, y: 600.0 }));
  // The menu bar's menu button, in the strip's top left corner, inside its margin.
  let over: Vec<RenderUiOverlayVertex> = move_to(&mut layer, Some(PlatformPointer { x: 20.0, y: 12.0 }));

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
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.set_tools(true);
  draw(&mut layer);
  click(&mut layer, 640.0, 600.0);
  layer.build(DevtoolsBuild::over(VIEW));

  assert_eq!(layer.take_view_click(), Some(DevtoolsViewClick { x: 640.0, y: 600.0 }));
}

#[test]
fn shows_a_toast_while_the_drawer_is_shut_a_failure_in_the_error_colour_until_its_time() {
  let error: [u8; 4] = egui::Visuals::dark().error_fg_color.to_array();
  let is_error = |vertices: &[RenderUiOverlayVertex]| vertices.iter().any(|vertex| vertex.color == error);
  let toast = |is_failed: bool, at: Instant| DevtoolsToast {
    line: String::from("render.texture_lod = 2"),
    is_failed,
    at,
  };
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let plain: usize = draw(&mut layer).len();

  layer.toast(toast(false, Instant::now()));

  let shown: Vec<RenderUiOverlayVertex> = draw(&mut layer);

  assert!(shown.len() > plain, "{} over {plain}", shown.len());
  assert!(!is_error(&shown));

  layer.toast(toast(true, Instant::now()));

  assert!(is_error(&draw(&mut layer)), "a failure in the error colour");

  // Past its time it is gone, by the build alone.
  let old: Instant = Instant::now()
    .checked_sub(DevtoolsToast::LIFE + Duration::from_secs(1))
    .expect("a clock this far on");

  layer.toast(toast(false, old));

  assert_eq!(draw(&mut layer).len(), plain);

  // None while the drawer shows the answer in its log; opening it lets a toast shown go.
  layer.toast(toast(true, Instant::now()));
  layer.take(&create_key(DevtoolsKeys::CONSOLE, true, false), VIEW);

  assert!(!is_error(&draw(&mut layer)));

  layer.toast(toast(true, Instant::now()));

  assert!(!is_error(&draw(&mut layer)), "none is taken while it is open");
}

#[test]
fn frames_send_the_font_atlas_first_then_meshes() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();
  let readout: [String; 1] = [String::from("Tick 1")];
  let first: DevtoolsFrame = layer.build(DevtoolsBuild {
    frame: &readout,
    ..DevtoolsBuild::over(VIEW)
  });

  assert!(!first.textures.set.is_empty());

  // egui sizes a new area on its first pass without drawing it.
  let frame: DevtoolsFrame = layer.build(DevtoolsBuild {
    frame: &readout,
    ..DevtoolsBuild::over(VIEW)
  });

  assert!(!frame.ui_overlay.meshes.is_empty());
  assert!(
    frame
      .ui_overlay
      .meshes
      .iter()
      .all(|mesh| mesh.indices.iter().all(|index| (*index as usize) < mesh.vertices.len()))
  );
}

#[test]
fn times_each_build_by_its_run_and_its_tessellation_and_nothing_before_the_first() {
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  assert_eq!(layer.get_build_times(), DevtoolsBuildTimes::default());

  let readout: [String; 1] = [String::from("Tick 1")];
  let began: Instant = Instant::now();

  drop(layer.build(DevtoolsBuild {
    frame: &readout,
    ..DevtoolsBuild::over(VIEW)
  }));

  let took: Duration = began.elapsed();
  let times: DevtoolsBuildTimes = layer.get_build_times();

  // The first build lays the font atlas out, so its run takes some time on any machine.
  assert!(times.run > Duration::ZERO, "{times:?}");
  assert!(times.run + times.tessellation <= took, "{times:?} within {took:?}");
}
