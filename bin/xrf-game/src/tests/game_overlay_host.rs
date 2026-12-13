//! The overlay host joined with the developer tools and the player's screens, as the game builds it: the tools' keys,
//! the holds and Escape's order, the clipboard, view clicks, and the work area the parts share.

use std::time::Duration;

use log::Level;
use xrf_game_devtools::{
  DevtoolsAlifePanel, DevtoolsEntry, DevtoolsEntryKind, DevtoolsKeys, DevtoolsMenu, DevtoolsMenuBar, DevtoolsMenuItem,
  DevtoolsPanel,
};
use xrf_game_overlay::{
  OverlayBuild, OverlayHold, OverlayHolds, OverlayLoading, OverlayView, OverlayViewClick, OverlayWorkArea,
};
use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformMouseButton, PlatformPointer, PlatformScancode};
use xrf_game_ui::{UiHud, UiMainMenu, UiMainMenuItem};
use xrf_renderer_contract::RenderUiOverlayVertex;

use crate::overlay::game_overlay_build::GameOverlayBuild;
use crate::overlay::game_overlay_host::GameOverlayHost;
use crate::overlay::game_overlay_taken::GameOverlayTaken;
use crate::screen::game_player_overlay::GamePlayerOverlay;

const VIEW: OverlayView = OverlayView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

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

/// Builds `build` under the game's `holds`.
fn build_under<'a>(
  host: &'a mut GameOverlayHost,
  holds: OverlayHolds,
  build: GameOverlayBuild<'a>,
) -> Vec<RenderUiOverlayVertex> {
  host
    .build(GameOverlayBuild {
      overlay: OverlayBuild { holds, ..build.overlay },
      ..build
    })
    .ui_overlay
    .meshes
    .into_iter()
    .flat_map(|mesh| mesh.vertices)
    .collect()
}

/// Builds the bare view under `holds` twice, as egui lays a new area out unseen in its first build, returning the
/// second build's vertices.
fn draw(host: &mut GameOverlayHost, holds: OverlayHolds) -> Vec<RenderUiOverlayVertex> {
  build_under(host, holds, GameOverlayBuild::over(VIEW));
  build_under(host, holds, GameOverlayBuild::over(VIEW))
}

/// Left-clicks `view` coordinates `x`, `y` under `holds` as the bridge does: moves there, then presses and releases
/// between two builds.
fn click_in(host: &mut GameOverlayHost, view: OverlayView, holds: OverlayHolds, at: PlatformPointer) {
  let button = |is_down: bool| PlatformEvent {
    at: Duration::ZERO,
    kind: PlatformEventKind::MouseButton {
      button: PlatformMouseButton::Left,
      is_down,
      x: at.x,
      y: at.y,
    },
  };

  host.take(&create_move(at.x, at.y), view, holds);
  host.take(&button(true), view, holds);
  host.take(&button(false), view, holds);
}

fn click(host: &mut GameOverlayHost, holds: OverlayHolds, x: f32, y: f32) {
  click_in(host, VIEW, holds, PlatformPointer { x, y });
}

/// Creates the host with the drawer open, built until egui has laid it out.
fn create_open_drawer() -> GameOverlayHost {
  let mut host: GameOverlayHost = GameOverlayHost::default();

  host.take(&press(DevtoolsKeys::CONSOLE), VIEW, NONE);
  draw(&mut host, NONE);

  host
}

/// Presses `scancode` with Control held, as for copy or paste.
fn press_with_control(host: &mut GameOverlayHost, scancode: PlatformScancode) {
  for event in [
    press(CONTROL),
    press(scancode),
    create_key(scancode, false, false),
    create_key(CONTROL, false, false),
  ] {
    host.take(&event, VIEW, NONE);
  }
}

/// Creates the host with the console open over a record, an entered line and its answer.
fn create_open_console() -> GameOverlayHost {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let console = host.get_devtools_mut().get_console_mut();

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
  host.take(&press(DevtoolsKeys::CONSOLE), VIEW, NONE);
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));

  host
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

#[test]
fn console_key_toggles_the_drawer_on_press_only_whatever_holds() {
  let mut host: GameOverlayHost = GameOverlayHost::default();

  for holds in [NONE, TOOLS] {
    assert_eq!(
      host.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds),
      GameOverlayTaken::Kept
    );
    assert!(host.is_drawer_open());

    for event in [
      create_key(DevtoolsKeys::CONSOLE, true, true),
      create_key(DevtoolsKeys::CONSOLE, false, false),
    ] {
      assert_eq!(host.take(&event, VIEW, holds), GameOverlayTaken::Kept);
    }

    assert!(host.is_drawer_open());
    assert_eq!(
      host.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds),
      GameOverlayTaken::Kept
    );
    assert!(!host.is_drawer_open());
  }
}

#[test]
fn asks_tools_mode_and_the_pause_by_their_keys_whatever_holds() {
  let mut host: GameOverlayHost = GameOverlayHost::default();

  for holds in [NONE, TOOLS, OverlayHolds { is_menu: true, ..NONE }] {
    assert_eq!(
      host.take(&press(DevtoolsKeys::TOOLS), VIEW, holds),
      GameOverlayTaken::ToolsAsked
    );
    assert_eq!(
      host.take(&press(DevtoolsKeys::PAUSE), VIEW, holds),
      GameOverlayTaken::PauseAsked
    );

    for scancode in [DevtoolsKeys::TOOLS, DevtoolsKeys::PAUSE] {
      assert_eq!(
        host.take(&create_key(scancode, true, true), VIEW, holds),
        GameOverlayTaken::Kept,
        "a repeat asks nothing and is kept from the game"
      );
      assert_eq!(
        host.take(&create_key(scancode, false, false), VIEW, holds),
        GameOverlayTaken::Kept
      );
    }
  }
}

#[test]
fn holds_input_while_anything_holds_and_escape_closes_the_front_first() {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let forward = || press(PlatformScancode(26));
  let close = || press(PlatformScancode::ESCAPE);

  assert_eq!(
    host.take(&forward(), VIEW, NONE),
    GameOverlayTaken::Passed,
    "nothing holds: the game's"
  );
  assert_eq!(
    host.take(&create_move(10.0, 20.0), VIEW, NONE),
    GameOverlayTaken::Passed
  );
  assert_eq!(host.take(&close(), VIEW, NONE), GameOverlayTaken::Passed, "Escape too");

  // Everything open: the drawer shuts here first, then each hold the game owns is asked closed in turn.
  let mut holds: OverlayHolds = OverlayHolds {
    is_drawer: false,
    is_tools: true,
    is_screen: true,
    is_menu: true,
  };

  host.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds);

  assert_eq!(host.take(&forward(), VIEW, holds), GameOverlayTaken::Kept);
  assert_eq!(host.take(&create_move(10.0, 20.0), VIEW, holds), GameOverlayTaken::Kept);
  assert_eq!(host.take(&close(), VIEW, holds), GameOverlayTaken::Kept);
  assert!(!host.is_drawer_open(), "the drawer shuts first");
  assert_eq!(
    host.take(&close(), VIEW, holds),
    GameOverlayTaken::CloseAsked(OverlayHold::Tools)
  );

  // The game turns each off as asked, and the next is asked; asked again before, the same one is.
  holds.is_tools = false;

  assert_eq!(
    host.take(&close(), VIEW, holds),
    GameOverlayTaken::CloseAsked(OverlayHold::Screen)
  );
  assert_eq!(
    host.take(&close(), VIEW, holds),
    GameOverlayTaken::CloseAsked(OverlayHold::Screen)
  );

  holds.is_screen = false;

  assert_eq!(
    host.take(&close(), VIEW, holds),
    GameOverlayTaken::CloseAsked(OverlayHold::Menu)
  );
  assert_eq!(host.hold(holds).get_front(), Some(OverlayHold::Menu));

  holds.is_menu = false;

  assert!(!host.hold(holds).is_any());
  assert_eq!(
    host.take(&close(), VIEW, holds),
    GameOverlayTaken::Passed,
    "then Escape is the game's"
  );
}

#[test]
fn copies_the_rows_that_show_where_no_field_has_a_selection() {
  let mut host: GameOverlayHost = create_open_console();

  assert_eq!(host.take_copied(), None, "nothing is copied unasked");

  press_with_control(&mut host, KEY_C);
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));

  assert_eq!(
    host.take_copied().as_deref(),
    Some("WARN  a key is missing\n> status\nTick 980")
  );
  assert_eq!(host.take_copied(), None, "taken once");
}

#[test]
fn copies_a_fields_selection_over_the_rows() {
  let mut host: GameOverlayHost = create_open_console();

  host.paste(String::from("noclip"));
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));
  press_with_control(&mut host, KEY_A);
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));
  press_with_control(&mut host, KEY_C);
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));

  assert_eq!(host.take_copied().as_deref(), Some("noclip"));
}

#[test]
fn asks_for_the_clipboard_on_a_paste_only_and_types_what_it_is_handed() {
  let mut host: GameOverlayHost = create_open_console();

  assert!(!host.take_paste_asked());

  press_with_control(&mut host, KEY_V);

  assert!(host.take_paste_asked());
  assert!(!host.take_paste_asked(), "asked once");

  host.paste(String::from("alife_status"));
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));

  assert_eq!(
    host.get_devtools_mut().get_console_mut().take_typed().as_deref(),
    Some("alife_status")
  );
}

#[test]
fn types_nowhere_in_tools_mode_with_the_drawer_shut() {
  let mut host: GameOverlayHost = GameOverlayHost::default();

  draw(&mut host, TOOLS);

  assert_eq!(
    host.take(&create_text("w"), VIEW, TOOLS),
    GameOverlayTaken::Kept,
    "kept from the game"
  );

  draw(&mut host, TOOLS);
  host.take(&press(DevtoolsKeys::CONSOLE), VIEW, TOOLS);
  draw(&mut host, TOOLS);

  assert_eq!(
    host.get_devtools_mut().get_console_mut().take_typed(),
    None,
    "nothing reached the console's line"
  );
}

#[test]
fn keeps_a_click_on_the_view_below_the_drawer_in_points_once() {
  let mut host: GameOverlayHost = create_open_drawer();

  click(&mut host, NONE, 640.0, 600.0);
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));

  assert_eq!(host.take_view_click(), Some(OverlayViewClick { x: 640.0, y: 600.0 }));
  assert_eq!(host.take_view_click(), None, "taken once");

  // A window whose own coordinates are half its device pixels reports the click in twice as many points.
  click_in(
    &mut host,
    OverlayView {
      pixel_density: 2.0,
      ..VIEW
    },
    NONE,
    PlatformPointer { x: 300.0, y: 250.0 },
  );
  build_under(&mut host, NONE, GameOverlayBuild::over(VIEW));

  assert_eq!(host.take_view_click(), Some(OverlayViewClick { x: 600.0, y: 500.0 }));
}

#[test]
fn keeps_no_click_on_the_drawer_or_a_panel() {
  let mut host: GameOverlayHost = create_open_drawer();
  let mut alife: DevtoolsAlifePanel = DevtoolsAlifePanel::default();
  let mut build = |host: &mut GameOverlayHost| {
    build_under(
      host,
      NONE,
      GameOverlayBuild {
        panels: vec![&mut alife as &mut dyn DevtoolsPanel],
        ..GameOverlayBuild::over(VIEW)
      },
    );
  };

  build(&mut host);
  build(&mut host);

  // The drawer fills the top 40% of the window, the panel the right of the work area below it.
  click(&mut host, NONE, 640.0, 100.0);
  build(&mut host);
  click(&mut host, NONE, 1100.0, 330.0);
  build(&mut host);

  assert_eq!(host.take_view_click(), None);

  click(&mut host, NONE, 200.0, 600.0);
  build(&mut host);

  assert_eq!(
    host.take_view_click(),
    Some(OverlayViewClick { x: 200.0, y: 600.0 }),
    "the view left of the panel"
  );
}

#[test]
fn keeps_no_click_while_nothing_picks_or_a_load_shows() {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let screen: OverlayHolds = OverlayHolds {
    is_screen: true,
    ..NONE
  };

  for holds in [NONE, screen, OverlayHolds { is_menu: true, ..NONE }] {
    draw(&mut host, holds);
    click(&mut host, holds, 640.0, 600.0);
    build_under(&mut host, holds, GameOverlayBuild::over(VIEW));

    assert_eq!(
      host.take_view_click(),
      None,
      "{holds:?}: the click is the game's or a screen's"
    );
  }

  let mut host: GameOverlayHost = create_open_drawer();
  let loading: OverlayLoading = OverlayLoading {
    title: String::from("Zaton"),
    progress: 0.5,
    detail: String::from("sectors"),
  };
  let build = |host: &mut GameOverlayHost| {
    build_under(
      host,
      NONE,
      GameOverlayBuild {
        overlay: OverlayBuild {
          loading: Some(&loading),
          ..OverlayBuild::over(VIEW)
        },
        ..GameOverlayBuild::over(VIEW)
      },
    );
  };

  build(&mut host);
  click(&mut host, NONE, 640.0, 600.0);
  build(&mut host);

  assert_eq!(host.take_view_click(), None, "nothing is picked during a load");
}

#[test]
fn keeps_a_click_on_the_view_in_tools_mode_with_the_drawer_shut_but_none_that_closes_a_menu() {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar();
  let mut build = |host: &mut GameOverlayHost| {
    build_under(
      host,
      TOOLS,
      GameOverlayBuild {
        menu_bar: Some(&mut menu_bar),
        ..GameOverlayBuild::over(VIEW)
      },
    );
  };

  build(&mut host);
  build(&mut host);
  click(&mut host, TOOLS, 640.0, 600.0);
  build(&mut host);

  assert_eq!(host.take_view_click(), Some(OverlayViewClick { x: 640.0, y: 600.0 }));

  // The menu bar's menu button, in the strip's top left corner, inside its margin.
  click(&mut host, TOOLS, 20.0, 12.0);
  build(&mut host);
  click(&mut host, TOOLS, 640.0, 600.0);
  build(&mut host);

  assert_eq!(host.take_view_click(), None, "the click closed the menu");

  // egui forgets the closed menu a build later, as many builds pass between two clicks of a hand.
  build(&mut host);
  click(&mut host, TOOLS, 640.0, 600.0);
  build(&mut host);

  assert_eq!(host.take_view_click(), Some(OverlayViewClick { x: 640.0, y: 600.0 }));
}

#[test]
fn escape_leaves_tools_mode_with_a_menu_open_and_the_menu_with_it() {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar();
  let mut count = |host: &mut GameOverlayHost, holds: OverlayHolds| {
    build_under(
      host,
      holds,
      GameOverlayBuild {
        menu_bar: Some(&mut menu_bar),
        ..GameOverlayBuild::over(VIEW)
      },
    );
    build_under(
      host,
      holds,
      GameOverlayBuild {
        menu_bar: Some(&mut menu_bar),
        ..GameOverlayBuild::over(VIEW)
      },
    )
    .len()
  };
  let open: usize = count(&mut host, TOOLS);

  click(&mut host, TOOLS, 20.0, 12.0);

  assert!(count(&mut host, TOOLS) > open, "the menu opened under the strip");
  assert_eq!(
    host.take(&press(PlatformScancode::ESCAPE), VIEW, TOOLS),
    GameOverlayTaken::CloseAsked(OverlayHold::Tools),
    "a menu open keeps no key from the overlay"
  );

  // The game turns it off as asked, and on again later: no menu shows.
  count(&mut host, NONE);
  host.take(&create_move(900.0, 600.0), VIEW, TOOLS);

  assert_eq!(count(&mut host, TOOLS), open, "on again, no menu shows");
}

#[test]
fn a_move_naming_no_place_leaves_the_pointer_where_it_was() {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let mut menu_bar: DevtoolsMenuBar = create_menu_bar();
  // Every vertex drawn once the host took a move to `position`, built twice so egui lays out what it took.
  let mut move_to = |host: &mut GameOverlayHost, position: Option<PlatformPointer>| -> Vec<RenderUiOverlayVertex> {
    host.take(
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
    build_under(
      host,
      TOOLS,
      GameOverlayBuild {
        menu_bar: Some(&mut menu_bar),
        ..GameOverlayBuild::over(VIEW)
      },
    );
    build_under(
      host,
      TOOLS,
      GameOverlayBuild {
        menu_bar: Some(&mut menu_bar),
        ..GameOverlayBuild::over(VIEW)
      },
    )
  };

  let away: Vec<RenderUiOverlayVertex> = move_to(&mut host, Some(PlatformPointer { x: 640.0, y: 600.0 }));
  // The menu bar's menu button, in the strip's top left corner, inside its margin.
  let over: Vec<RenderUiOverlayVertex> = move_to(&mut host, Some(PlatformPointer { x: 20.0, y: 12.0 }));

  assert_ne!(over, away, "the pointer over the menu button lights it");
  assert_eq!(
    move_to(&mut host, None),
    over,
    "a turn naming no place leaves the pointer over the button, not at the window's corner"
  );
  assert_eq!(
    move_to(&mut host, Some(PlatformPointer { x: 640.0, y: 600.0 })),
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
  let mut host: GameOverlayHost = GameOverlayHost::default();

  draw(&mut host, NONE);

  let work_area: OverlayWorkArea = host.get_work_area();

  assert_eq!(work_area.corners, Default::default());
  assert_eq!(work_area.panels, work_area.free, "no readout, no work area taken");

  for (holds, is_open) in [(NONE, false), (TOOLS, false), (TOOLS, true)] {
    if is_open != host.is_drawer_open() {
      host.take(&press(DevtoolsKeys::CONSOLE), VIEW, holds);
    }

    // egui sizes a new area on its first pass, where it stands from the next.
    for _ in 0..2 {
      build_under(
        &mut host,
        holds,
        GameOverlayBuild {
          frame: &frame,
          camera: &camera,
          ..GameOverlayBuild::over(VIEW)
        },
      );
    }

    let work_area: OverlayWorkArea = host.get_work_area();
    let strips: f32 = [
      host.get_devtools_mut().get_layout().menu_bar,
      host.get_devtools_mut().get_layout().drawer,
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
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let build = |host: &mut GameOverlayHost, view: OverlayView, holds: OverlayHolds, notice: Option<&str>| {
    let overlay: OverlayBuild<'_> = OverlayBuild {
      notice,
      ..OverlayBuild::over(view)
    };

    // egui sizes a new area on its first pass, where it stands from the next.
    build_under(
      host,
      holds,
      GameOverlayBuild {
        overlay,
        frame: &frame,
        camera: &camera,
        ..GameOverlayBuild::over(view)
      },
    );
    build_under(
      host,
      holds,
      GameOverlayBuild {
        overlay,
        frame: &frame,
        camera: &camera,
        ..GameOverlayBuild::over(view)
      },
    )
  };
  let narrow: OverlayView = OverlayView {
    width: 640,
    height: 720,
    ..VIEW
  };

  for view in [VIEW, narrow] {
    for (holds, is_open) in [(NONE, false), (TOOLS, false), (TOOLS, true)] {
      if is_open != host.is_drawer_open() {
        host.take(&press(DevtoolsKeys::CONSOLE), view, holds);
      }

      let vertices: Vec<RenderUiOverlayVertex> = build(&mut host, view, holds, Some(notice));
      let work_area: OverlayWorkArea = host.get_work_area();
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
    let vertices: Vec<RenderUiOverlayVertex> = build(&mut host, view, TOOLS, None);
    let work_area: OverlayWorkArea = host.get_work_area();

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

/// Creates the main menu with a Start and a Quit button, over a game when `is_over_game`.
fn create_main_menu(is_over_game: bool) -> UiMainMenu {
  let mut menu: UiMainMenu = UiMainMenu::default();

  menu.set_items(
    vec![
      UiMainMenuItem::new("Start", "start all"),
      UiMainMenuItem::new("Quit", "quit"),
    ],
    is_over_game,
  );

  menu
}

#[test]
fn builds_the_main_menu_while_lent_dims_a_game_under_it_and_hides_it_in_tools_mode() {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let menu: OverlayHolds = OverlayHolds { is_menu: true, ..NONE };
  let count = |host: &mut GameOverlayHost, holds: OverlayHolds, main_menu: Option<&mut UiMainMenu>| {
    let mut main_menu: Option<&mut UiMainMenu> = main_menu;

    build_under(
      host,
      holds,
      GameOverlayBuild {
        main_menu: main_menu.as_deref_mut(),
        ..GameOverlayBuild::over(VIEW)
      },
    );
    build_under(
      host,
      holds,
      GameOverlayBuild {
        main_menu,
        ..GameOverlayBuild::over(VIEW)
      },
    )
    .len()
  };
  let mut over_none: UiMainMenu = create_main_menu(false);
  let mut over_game: UiMainMenu = create_main_menu(true);
  let bare: usize = count(&mut host, menu, None);
  let shown: usize = count(&mut host, menu, Some(&mut over_none));

  assert!(shown > bare, "the menu's buttons");
  assert!(
    count(&mut host, menu, Some(&mut over_game)) > shown,
    "and the game dimmed under them"
  );

  let tools: OverlayHolds = OverlayHolds { is_tools: true, ..menu };
  let bare: usize = count(&mut host, tools, None);

  assert_eq!(
    count(&mut host, tools, Some(&mut over_game)),
    bare,
    "tools mode shows the level the menu covers"
  );
}

#[test]
fn paints_the_players_screens_over_the_game_above_the_camera_readout_and_never_over_a_load() {
  let mut host: GameOverlayHost = GameOverlayHost::default();
  let camera: [String; 1] = [String::from("x 1.0 y 2.0 z 3.0")];
  let loading: OverlayLoading = OverlayLoading {
    title: String::from("Zaton"),
    detail: String::new(),
    progress: 0.5,
  };
  // Every vertex of the second of two builds, as a new area paints nothing in its first.
  let draw = |host: &mut GameOverlayHost, player: &mut GamePlayerOverlay, loading: Option<&OverlayLoading>| {
    let mut build = |player: &mut GamePlayerOverlay| {
      host.build(GameOverlayBuild {
        overlay: OverlayBuild {
          loading,
          ..OverlayBuild::over(VIEW)
        },
        camera: &camera,
        player: Some(player),
        ..GameOverlayBuild::over(VIEW)
      })
    };

    build(player);
    build(player)
      .ui_overlay
      .meshes
      .into_iter()
      .flat_map(|mesh| mesh.vertices)
      .collect::<Vec<RenderUiOverlayVertex>>()
  };
  let count = |host: &mut GameOverlayHost, player: &mut GamePlayerOverlay, loading: Option<&OverlayLoading>| {
    draw(host, player, loading).len()
  };
  let mut bare: GamePlayerOverlay = GamePlayerOverlay::default();
  let mut hud: GamePlayerOverlay = GamePlayerOverlay {
    hud: Some(UiHud {
      readout: vec![String::from("30 / 90")],
      ..UiHud::default()
    }),
    ..GamePlayerOverlay::default()
  };
  let plain: usize = count(&mut host, &mut bare, None);

  assert!(count(&mut host, &mut hud, None) > plain, "the HUD over the game");

  // What the HUD adds, the camera readout drawn the same in both, stands above the corner the readout takes.
  let under: Vec<RenderUiOverlayVertex> = draw(&mut host, &mut bare, None);
  let over: Vec<RenderUiOverlayVertex> = draw(&mut host, &mut hud, None);
  let corner: egui::Rect = host.get_work_area().corners.bottom_right.expect("the camera readout");
  let added: Vec<&RenderUiOverlayVertex> = over.iter().filter(|vertex| !under.contains(vertex)).collect();

  assert!(!added.is_empty());
  assert!(
    added.iter().all(|vertex| vertex.position[1] <= corner.top()),
    "the HUD's readout clear of the camera readout at {corner:?}"
  );

  let loaded: usize = count(&mut host, &mut bare, Some(&loading));

  assert_eq!(
    count(&mut host, &mut hud, Some(&loading)),
    loaded,
    "nothing over a load"
  );
}
