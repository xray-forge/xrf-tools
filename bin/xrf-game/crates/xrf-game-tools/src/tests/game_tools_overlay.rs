//! The tools' half of the overlay on the game's host, joined as the game's overlay joins them: the tools' keys, the
//! holds and Escape's order, the clipboard, view clicks, and the work area the menu bar, the drawer, the readouts and
//! the panels share.

use std::time::Duration;

use log::Level;
use xrf_game_devtools::{
  DevtoolsAlifePanel, DevtoolsBuild, DevtoolsConsole, DevtoolsEntry, DevtoolsEntryKind, DevtoolsKeys, DevtoolsMenu,
  DevtoolsMenuBar, DevtoolsMenuItem, DevtoolsPanel, DevtoolsSuggestion,
};
use xrf_game_overlay::{
  OverlayBuild, OverlayHold, OverlayHolds, OverlayHost, OverlayLoading, OverlayTaken, OverlayView, OverlayViewClick,
  OverlayWorkArea,
};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode};
use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::overlay::game_tools_taken::GameToolsTaken;
use crate::tests::fixtures::{OVERLAY_VIEW as VIEW, ToolsHost, build_tools};

/// Nothing of the game's holding input.
const NONE: OverlayHolds = OverlayHolds {
  is_drawer: false,
  is_tools: false,
  is_screen: false,
  is_menu: false,
};

/// Tools mode on, as the game holds it.
const TOOLS: OverlayHolds = OverlayHolds { is_tools: true, ..NONE };

/// Left Control scancode; C, V and A follow.
const CONTROL: PlatformScancode = PlatformScancode(224);
const KEY_C: PlatformScancode = PlatformScancode(6);
const KEY_V: PlatformScancode = PlatformScancode(25);
const KEY_A: PlatformScancode = PlatformScancode(4);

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

fn press(scancode: PlatformScancode) -> PlatformEvent {
  create_key(scancode, true, false)
}

fn create_move(x: f32, y: f32) -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::MouseMoved {
      position: Some(PlatformPointer { x, y }),
      dx: 1.0,
      dy: 1.0,
    },
  }
}

fn create_text(text: &str) -> PlatformEvent {
  PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::Text {
      text: String::from(text),
    },
  }
}

/// Builds `overlay` with `devtools` lent under the game's `holds`, returning its vertices.
fn build_under(
  host: &mut OverlayHost,
  holds: OverlayHolds,
  overlay: OverlayBuild<'_>,
  devtools: DevtoolsBuild<'_>,
) -> Vec<RenderUiOverlayVertex> {
  build_tools(host, OverlayBuild { holds, ..overlay }, devtools)
    .ui_overlay
    .meshes
    .into_iter()
    .flat_map(|mesh| mesh.vertices)
    .collect()
}

/// Builds the bare view with the drawer alone under `holds`.
fn build_bare(tools: &mut ToolsHost, holds: OverlayHolds) -> Vec<RenderUiOverlayVertex> {
  build_under(&mut tools.host, holds, OverlayBuild::over(VIEW), tools.drawer.lend())
}

/// Builds the bare view under `holds` twice, as egui lays a new area out unseen in its first build, returning the
/// second build's vertices.
fn draw(tools: &mut ToolsHost, holds: OverlayHolds) -> Vec<RenderUiOverlayVertex> {
  build_bare(tools, holds);
  build_bare(tools, holds)
}

/// Left-clicks `view` coordinates `x`, `y` under `holds` as the bridge does: moves there, then presses and releases
/// between two builds.
fn click_in(tools: &mut ToolsHost, view: OverlayView, holds: OverlayHolds, at: PlatformPointer) {
  let button = |is_down: bool| PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down,
      x: at.x,
      y: at.y,
    },
  };

  tools.take(&create_move(at.x, at.y), view, holds);
  tools.take(&button(true), view, holds);
  tools.take(&button(false), view, holds);
}

fn click(tools: &mut ToolsHost, holds: OverlayHolds, x: f32, y: f32) {
  click_in(tools, VIEW, holds, PlatformPointer { x, y });
}

/// Creates the host with the drawer open, built until egui has laid it out.
fn create_open_drawer() -> ToolsHost {
  let mut tools: ToolsHost = ToolsHost::default();

  tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, NONE);
  draw(&mut tools, NONE);

  tools
}

/// Presses `scancode` with Control held, as for copy or paste.
fn press_with_control(tools: &mut ToolsHost, scancode: PlatformScancode) {
  for event in [
    press(CONTROL),
    press(scancode),
    create_key(scancode, false, false),
    create_key(CONTROL, false, false),
  ] {
    tools.take(&event, VIEW, NONE);
  }
}

/// Creates the host with the console open over a record, an entered line and its answer.
fn create_open_console() -> ToolsHost {
  let mut tools: ToolsHost = ToolsHost::default();
  let console: &mut DevtoolsConsole = tools.drawer.get_layer_mut().get_console_mut();

  console.push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Log {
      level: Level::Warn,
      target: String::from("xrf_game::config"),
    },
    text: String::from("a key is missing"),
  });
  console.push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Echo { by: None },
    text: String::from("status"),
  });
  console.push(DevtoolsEntry {
    kind: DevtoolsEntryKind::Answer,
    text: String::from("Tick 980"),
  });
  tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, NONE);
  build_bare(&mut tools, NONE);

  tools
}

/// Creates a menu bar with one General menu holding Quit.
fn create_menu_bar() -> DevtoolsMenuBar {
  let mut menu_bar: DevtoolsMenuBar = DevtoolsMenuBar::default();

  menu_bar.set_menus(vec![DevtoolsMenu {
    title: String::from("General"),
    items: vec![DevtoolsMenuItem::new("Quit", "quit")],
  }]);

  menu_bar
}

/// Builds the bare view with `menu_bar` lent under `holds`.
fn build_with_menu_bar(
  tools: &mut ToolsHost,
  holds: OverlayHolds,
  menu_bar: &mut DevtoolsMenuBar,
) -> Vec<RenderUiOverlayVertex> {
  build_under(
    &mut tools.host,
    holds,
    OverlayBuild::over(VIEW),
    DevtoolsBuild {
      menu_bar: Some(menu_bar),
      ..tools.drawer.lend()
    },
  )
}

#[test]
fn console_key_toggles_the_drawer_on_press_only_whatever_holds() {
  let mut tools: ToolsHost = ToolsHost::default();

  for holds in [NONE, TOOLS] {
    assert_eq!(
      tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds),
      OverlayTaken::Kept
    );
    assert!(tools.drawer.is_open());

    for event in [
      create_key(DevtoolsKeys::CONSOLE, true, true),
      create_key(DevtoolsKeys::CONSOLE, false, false),
    ] {
      assert_eq!(tools.take(&event, VIEW, holds), OverlayTaken::Kept);
    }

    assert!(tools.drawer.is_open());
    assert_eq!(
      tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds),
      OverlayTaken::Kept
    );
    assert!(!tools.drawer.is_open());
  }
}

#[test]
fn asks_tools_mode_by_its_key_whatever_holds_and_leaves_the_pause_key_to_the_game() {
  // The tools read their keys before any hold is asked, so what holds cannot change the answer.
  let ToolsHost { mut host, mut drawer } = ToolsHost::default();

  assert_eq!(
    drawer.take_key(&press(DevtoolsKeys::TOOLS), &mut host),
    GameToolsTaken::ToolsAsked
  );
  assert_eq!(
    drawer.take_key(&create_key(DevtoolsKeys::TOOLS, true, true), &mut host),
    GameToolsTaken::Kept,
    "a repeat asks nothing and is kept from the game"
  );
  assert_eq!(
    drawer.take_key(&create_key(DevtoolsKeys::TOOLS, false, false), &mut host),
    GameToolsTaken::Kept
  );

  for scancode in [PlatformScancode(26), PlatformScancode::PAUSE] {
    assert_eq!(
      drawer.take_key(&press(scancode), &mut host),
      GameToolsTaken::Passed,
      "another key, Pause among them, is the game's to read"
    );
  }
}

#[test]
fn holds_input_while_anything_holds_and_escape_closes_the_front_first() {
  let mut tools: ToolsHost = ToolsHost::default();
  let forward = || press(PlatformScancode(26));
  let close = || press(PlatformScancode::ESCAPE);

  assert_eq!(
    tools.take(&forward(), VIEW, NONE),
    OverlayTaken::Passed,
    "nothing holds: the game's"
  );
  assert_eq!(tools.take(&create_move(10.0, 20.0), VIEW, NONE), OverlayTaken::Passed);
  assert_eq!(tools.take(&close(), VIEW, NONE), OverlayTaken::Passed, "Escape too");

  // Everything open: the drawer shuts here first, then each hold the game owns is asked closed in turn.
  let mut holds: OverlayHolds = OverlayHolds {
    is_drawer: false,
    is_tools: true,
    is_screen: true,
    is_menu: true,
  };

  tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds);

  assert_eq!(tools.take(&forward(), VIEW, holds), OverlayTaken::Kept);
  assert_eq!(tools.take(&create_move(10.0, 20.0), VIEW, holds), OverlayTaken::Kept);
  assert_eq!(tools.take(&close(), VIEW, holds), OverlayTaken::Kept);
  assert!(!tools.drawer.is_open(), "the drawer shuts first");
  assert_eq!(
    tools.take(&close(), VIEW, holds),
    OverlayTaken::CloseAsked(OverlayHold::Tools)
  );

  // The game turns each off as asked, and the next is asked; asked again before, the same one is.
  holds.is_tools = false;

  assert_eq!(
    tools.take(&close(), VIEW, holds),
    OverlayTaken::CloseAsked(OverlayHold::Screen)
  );
  assert_eq!(
    tools.take(&close(), VIEW, holds),
    OverlayTaken::CloseAsked(OverlayHold::Screen)
  );

  holds.is_screen = false;

  assert_eq!(
    tools.take(&close(), VIEW, holds),
    OverlayTaken::CloseAsked(OverlayHold::Menu)
  );
  assert_eq!(tools.drawer.hold(holds).get_front(), Some(OverlayHold::Menu));

  holds.is_menu = false;

  assert!(!tools.drawer.hold(holds).is_any());
  assert_eq!(
    tools.take(&close(), VIEW, holds),
    OverlayTaken::Passed,
    "then Escape is the game's"
  );
}

#[test]
fn escape_hides_the_suggestions_before_it_shuts_the_drawer_and_the_console_key_shuts_it_at_once() {
  let mut tools: ToolsHost = create_open_drawer();
  let suggest = |tools: &mut ToolsHost| {
    tools
      .drawer
      .get_layer_mut()
      .get_console_mut()
      .suggest(vec![DevtoolsSuggestion {
        text: String::from("status"),
        hint: String::new(),
        line: String::from("status"),
      }]);
  };

  suggest(&mut tools);

  assert_eq!(
    tools.take(&press(PlatformScancode::ESCAPE), VIEW, NONE),
    OverlayTaken::Kept
  );
  assert!(tools.drawer.is_open(), "the suggestions go first");

  tools.take(&press(PlatformScancode::ESCAPE), VIEW, NONE);

  assert!(!tools.drawer.is_open());

  tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, NONE);
  suggest(&mut tools);
  tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, NONE);

  assert!(!tools.drawer.is_open());
}

#[test]
fn copies_the_rows_that_show_where_no_field_has_a_selection() {
  let mut tools: ToolsHost = create_open_console();

  assert_eq!(tools.take_copied(), None, "nothing is copied unasked");

  press_with_control(&mut tools, KEY_C);
  build_bare(&mut tools, NONE);

  assert_eq!(
    tools.take_copied().as_deref(),
    Some("WARN  a key is missing\n> status\nTick 980")
  );
  assert_eq!(tools.take_copied(), None, "taken once");
}

#[test]
fn copies_a_fields_selection_over_the_rows() {
  let mut tools: ToolsHost = create_open_console();

  tools.host.paste(String::from("noclip"));
  build_bare(&mut tools, NONE);
  press_with_control(&mut tools, KEY_A);
  build_bare(&mut tools, NONE);
  press_with_control(&mut tools, KEY_C);
  build_bare(&mut tools, NONE);

  assert_eq!(tools.take_copied().as_deref(), Some("noclip"));
}

#[test]
fn asks_for_the_clipboard_on_a_paste_only_and_types_what_it_is_handed() {
  let mut tools: ToolsHost = create_open_console();

  assert!(!tools.host.take_paste_asked());

  press_with_control(&mut tools, KEY_V);

  assert!(tools.host.take_paste_asked());
  assert!(!tools.host.take_paste_asked(), "asked once");

  tools.host.paste(String::from("alife status"));
  build_bare(&mut tools, NONE);

  assert_eq!(
    tools.drawer.get_layer_mut().get_console_mut().take_typed().as_deref(),
    Some("alife status")
  );
}

#[test]
fn types_nowhere_in_tools_mode_with_the_drawer_shut() {
  let mut tools: ToolsHost = ToolsHost::default();

  draw(&mut tools, TOOLS);

  assert_eq!(
    tools.take(&create_text("w"), VIEW, TOOLS),
    OverlayTaken::Kept,
    "kept from the game"
  );

  draw(&mut tools, TOOLS);
  tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, TOOLS);
  draw(&mut tools, TOOLS);

  assert_eq!(
    tools.drawer.get_layer_mut().get_console_mut().take_typed(),
    None,
    "nothing reached the console's line"
  );
}

#[test]
fn keeps_a_click_on_the_view_below_the_drawer_in_points_once() {
  let mut tools: ToolsHost = create_open_drawer();

  click(&mut tools, NONE, 640.0, 600.0);
  build_bare(&mut tools, NONE);

  assert_eq!(
    tools.host.take_view_click(),
    Some(OverlayViewClick { x: 640.0, y: 600.0 })
  );
  assert_eq!(tools.host.take_view_click(), None, "taken once");

  // A window whose own coordinates are half its device pixels reports the click in twice as many points.
  click_in(
    &mut tools,
    OverlayView {
      pixel_density: 2.0,
      ..VIEW
    },
    NONE,
    PlatformPointer { x: 300.0, y: 250.0 },
  );
  build_bare(&mut tools, NONE);

  assert_eq!(
    tools.host.take_view_click(),
    Some(OverlayViewClick { x: 600.0, y: 500.0 })
  );
}

#[test]
fn keeps_no_click_on_the_drawer_or_a_panel() {
  let mut tools: ToolsHost = create_open_drawer();
  let mut alife: DevtoolsAlifePanel = DevtoolsAlifePanel::default();
  let mut build = |tools: &mut ToolsHost| {
    build_under(
      &mut tools.host,
      NONE,
      OverlayBuild::over(VIEW),
      DevtoolsBuild {
        panels: vec![&mut alife as &mut dyn DevtoolsPanel],
        ..tools.drawer.lend()
      },
    );
  };

  build(&mut tools);
  build(&mut tools);

  // The drawer fills the top 40% of the window, the panel the right of the work area below it.
  click(&mut tools, NONE, 640.0, 100.0);
  build(&mut tools);
  click(&mut tools, NONE, 1100.0, 330.0);
  build(&mut tools);

  assert_eq!(tools.host.take_view_click(), None);

  click(&mut tools, NONE, 200.0, 600.0);
  build(&mut tools);

  assert_eq!(
    tools.host.take_view_click(),
    Some(OverlayViewClick { x: 200.0, y: 600.0 }),
    "the view left of the panel"
  );
}

#[test]
fn keeps_no_click_while_nothing_picks_or_a_load_shows() {
  let mut tools: ToolsHost = ToolsHost::default();
  let screen: OverlayHolds = OverlayHolds {
    is_screen: true,
    ..NONE
  };

  for holds in [NONE, screen, OverlayHolds { is_menu: true, ..NONE }] {
    draw(&mut tools, holds);
    click(&mut tools, holds, 640.0, 600.0);
    build_bare(&mut tools, holds);

    assert_eq!(
      tools.host.take_view_click(),
      None,
      "{holds:?}: the click is the game's or a screen's"
    );
  }

  let mut tools: ToolsHost = create_open_drawer();
  let loading: OverlayLoading = OverlayLoading {
    title: String::from("Zaton"),
    progress: 0.5,
    detail: String::from("sectors"),
  };
  let build = |tools: &mut ToolsHost| {
    build_under(
      &mut tools.host,
      NONE,
      OverlayBuild {
        loading: Some(&loading),
        ..OverlayBuild::over(VIEW)
      },
      tools.drawer.lend(),
    );
  };

  build(&mut tools);
  click(&mut tools, NONE, 640.0, 600.0);
  build(&mut tools);

  assert_eq!(tools.host.take_view_click(), None, "nothing is picked during a load");
}

#[test]
fn keeps_a_click_on_the_view_in_tools_mode_with_the_drawer_shut_but_none_that_closes_a_menu() {
  let mut tools: ToolsHost = ToolsHost::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar();
  let mut build = |tools: &mut ToolsHost| {
    build_with_menu_bar(tools, TOOLS, &mut menu_bar);
  };

  build(&mut tools);
  build(&mut tools);
  click(&mut tools, TOOLS, 640.0, 600.0);
  build(&mut tools);

  assert_eq!(
    tools.host.take_view_click(),
    Some(OverlayViewClick { x: 640.0, y: 600.0 })
  );

  // The menu bar's menu button, in the strip's top left corner, inside its margin.
  click(&mut tools, TOOLS, 20.0, 12.0);
  build(&mut tools);
  click(&mut tools, TOOLS, 640.0, 600.0);
  build(&mut tools);

  assert_eq!(tools.host.take_view_click(), None, "the click closed the menu");

  // egui forgets the closed menu a build later, as many builds pass between two clicks of a hand.
  build(&mut tools);
  click(&mut tools, TOOLS, 640.0, 600.0);
  build(&mut tools);

  assert_eq!(
    tools.host.take_view_click(),
    Some(OverlayViewClick { x: 640.0, y: 600.0 })
  );
}

#[test]
fn escape_leaves_tools_mode_with_a_menu_open_and_the_menu_with_it() {
  let mut tools: ToolsHost = ToolsHost::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar();
  let mut count = |tools: &mut ToolsHost, holds: OverlayHolds| {
    build_with_menu_bar(tools, holds, &mut menu_bar);
    build_with_menu_bar(tools, holds, &mut menu_bar).len()
  };
  let open: usize = count(&mut tools, TOOLS);

  click(&mut tools, TOOLS, 20.0, 12.0);

  assert!(count(&mut tools, TOOLS) > open, "the menu opened under the strip");
  assert_eq!(
    tools.take(&press(PlatformScancode::ESCAPE), VIEW, TOOLS),
    OverlayTaken::CloseAsked(OverlayHold::Tools),
    "a menu open keeps no key from the overlay"
  );

  // The game turns it off as asked, and on again later: no menu shows.
  count(&mut tools, NONE);
  tools.take(&create_move(900.0, 600.0), VIEW, TOOLS);

  assert_eq!(count(&mut tools, TOOLS), open, "on again, no menu shows");
}

#[test]
fn a_move_naming_no_place_leaves_the_pointer_where_it_was() {
  let mut tools: ToolsHost = ToolsHost::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar();
  // Every vertex drawn once the host took a move to `position`, built twice so egui lays out what it took.
  let mut move_to = |tools: &mut ToolsHost, position: Option<PlatformPointer>| -> Vec<RenderUiOverlayVertex> {
    tools.take(
      &PlatformEvent {
        at: Duration::ZERO,
        kind: PlatformEventKind::MouseMoved {
          position,
          dx: 3.0,
          dy: -2.0,
        },
      },
      VIEW,
      TOOLS,
    );
    build_with_menu_bar(tools, TOOLS, &mut menu_bar);
    build_with_menu_bar(tools, TOOLS, &mut menu_bar)
  };

  let away: Vec<RenderUiOverlayVertex> = move_to(&mut tools, Some(PlatformPointer { x: 640.0, y: 600.0 }));
  // The menu bar's menu button, in the strip's top left corner, inside its margin.
  let over: Vec<RenderUiOverlayVertex> = move_to(&mut tools, Some(PlatformPointer { x: 20.0, y: 12.0 }));

  assert_ne!(over, away, "the pointer over the menu button lights it");
  assert_eq!(
    move_to(&mut tools, None),
    over,
    "a turn naming no place leaves the pointer over the button, not at the window's corner"
  );
  assert_eq!(
    move_to(&mut tools, Some(PlatformPointer { x: 640.0, y: 600.0 })),
    away,
    "a move naming one places it"
  );
}

#[test]
fn lays_the_bar_the_drawer_and_the_panels_room_out_from_the_top_between_the_readouts() {
  let frame: [String; 2] = [String::from("60 fps"), String::from("Tick 1")];
  let camera: [String; 3] = [
    String::from("Position 1 2 3"),
    String::from("Direction 0 0 1"),
    String::from("Level zaton"),
  ];
  let mut tools: ToolsHost = ToolsHost::default();

  draw(&mut tools, NONE);

  let work_area: OverlayWorkArea = tools.host.get_work_area();

  assert_eq!(work_area.corners, Default::default());
  assert_eq!(work_area.panels, work_area.free, "no readout, no work area taken");

  for (holds, is_open) in [(NONE, false), (TOOLS, false), (TOOLS, true)] {
    if is_open != tools.drawer.is_open() {
      tools.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds);
    }

    // egui sizes a new area on its first pass, where it stands from the next.
    for _ in 0..2 {
      build_under(
        &mut tools.host,
        holds,
        OverlayBuild::over(VIEW),
        DevtoolsBuild {
          frame: &frame,
          camera: &camera,
          ..tools.drawer.lend()
        },
      );
    }

    let work_area: OverlayWorkArea = tools.host.get_work_area();
    let strips: f32 = [
      tools.drawer.get_layer_mut().get_layout().menu_bar,
      tools.drawer.get_layer_mut().get_layout().drawer,
    ]
    .into_iter()
    .flatten()
    .map(|strip| strip.bottom())
    .fold(0.0, f32::max);
    let top: egui::Rect = work_area.corners.top_left.expect("the frame readout");
    let bottom: egui::Rect = work_area.corners.bottom_right.expect("the camera readout");

    assert_eq!(
      work_area.free.top(),
      strips,
      "the work area starts under the strips: {work_area:?}"
    );
    assert_eq!(work_area.free.bottom(), VIEW.height as f32);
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
  let mut tools: ToolsHost = ToolsHost::default();
  let build = |tools: &mut ToolsHost, view: OverlayView, holds: OverlayHolds, notice: Option<&str>| {
    let overlay: OverlayBuild<'_> = OverlayBuild {
      notice,
      ..OverlayBuild::over(view)
    };
    let build_once = |tools: &mut ToolsHost| {
      build_under(
        &mut tools.host,
        holds,
        overlay,
        DevtoolsBuild {
          frame: &frame,
          camera: &camera,
          ..tools.drawer.lend()
        },
      )
    };

    // egui sizes a new area on its first pass, where it stands from the next.
    build_once(tools);
    build_once(tools)
  };
  let narrow: OverlayView = OverlayView {
    width: 640,
    height: 720,
    ..VIEW
  };

  for view in [VIEW, narrow] {
    for (holds, is_open) in [(NONE, false), (TOOLS, false), (TOOLS, true)] {
      if is_open != tools.drawer.is_open() {
        tools.take(&press(DevtoolsKeys::CONSOLE), view, holds);
      }

      let vertices: Vec<RenderUiOverlayVertex> = build(&mut tools, view, holds, Some(notice));
      let work_area: OverlayWorkArea = tools.host.get_work_area();
      let shown: egui::Rect = work_area.notice.expect("the notice");
      let top: egui::Rect = work_area.corners.top_left.expect("the frame readout");
      let bottom: egui::Rect = work_area.corners.bottom_right.expect("the camera readout");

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
        work_area.panels.top() >= shown.bottom() && work_area.panels.top() >= top.bottom(),
        "the panels' room starts under it and the frame readout: {work_area:?}"
      );
      assert_eq!(
        work_area.panels.bottom(),
        bottom.top(),
        "over the camera readout: {work_area:?}"
      );
    }

    // Gone with the game's word for it: the work area is laid out as before.
    let vertices: Vec<RenderUiOverlayVertex> = build(&mut tools, view, TOOLS, None);
    let work_area: OverlayWorkArea = tools.host.get_work_area();

    assert_eq!(work_area.notice, None);
    assert!(
      !vertices.iter().any(|vertex| vertex.color == warn),
      "nothing in the warning colour"
    );
    assert_eq!(
      work_area.panels.top(),
      work_area.corners.top_left.expect("the frame readout").bottom()
    );
  }
}
