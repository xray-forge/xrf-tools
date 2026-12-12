use std::time::Duration;

use xrf_game_platform::{PlatformEvent, PlatformEventKind, PlatformScancode};

use crate::console::devtools_suggestion::DevtoolsSuggestion;
use crate::input::devtools_key::DevtoolsKey;
use crate::input::devtools_keys::DevtoolsKeys;
use crate::layer::devtools_build::DevtoolsBuild;
use crate::layer::devtools_layer::DevtoolsLayer;
use crate::layer::devtools_layout::DevtoolsLayout;
use crate::tests::fixtures::{DevtoolsHost, DevtoolsHostBuilt, VIEW};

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

#[test]
fn finds_its_keys_pressed_alone_and_owns_them_held_and_let_go() {
  for (scancode, key) in [
    (DevtoolsKeys::CONSOLE, DevtoolsKey::Console),
    (DevtoolsKeys::TOOLS, DevtoolsKey::Tools),
    (DevtoolsKeys::PAUSE, DevtoolsKey::Pause),
  ] {
    assert_eq!(DevtoolsKeys::find_press(&create_key(scancode, true, false)), Some(key));

    for event in [create_key(scancode, true, true), create_key(scancode, false, false)] {
      assert_eq!(DevtoolsKeys::find_press(&event), None, "{event:?} asks nothing");
      assert!(DevtoolsKeys::is_own(&event), "{event:?} is the tools' still");
    }
  }

  let forward: PlatformEvent = create_key(PlatformScancode(26), true, false);

  assert_eq!(DevtoolsKeys::find_press(&forward), None);
  assert!(!DevtoolsKeys::is_own(&forward), "the game's");
}

#[test]
fn console_drawer_opens_at_its_height_and_stays_there() {
  let host: DevtoolsHost = DevtoolsHost::new();
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  layer.set_open(true);

  // The drawer is all the tools draw without readouts: its lowest vertex is its bottom edge.
  let mut build: DevtoolsBuild<'_> = DevtoolsBuild::of(&mut layer);
  let bottoms: Vec<f32> = (0..6)
    .map(|_| {
      host
        .build(&mut build, Vec::new())
        .vertices
        .iter()
        .map(|vertex| vertex.pos.y)
        .fold(0.0, f32::max)
    })
    .collect();
  let expected: f32 = VIEW.y * 0.4;

  assert!(
    bottoms.iter().all(|bottom| (bottom - expected).abs() <= 2.0),
    "the drawer's bottom moved: {bottoms:?}, expected {expected}"
  );
}

#[test]
fn lays_the_bar_and_the_drawer_out_from_the_top() {
  let host: DevtoolsHost = DevtoolsHost::new();
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  host.draw(&mut DevtoolsBuild {
    is_tools: true,
    ..DevtoolsBuild::of(&mut layer)
  });

  let DevtoolsLayout { menu_bar, drawer, .. } = layer.get_layout();
  let strip: egui::Rect = menu_bar.expect("the menu bar's strip");

  assert_eq!(strip.top(), 0.0);
  assert_eq!(drawer, None);

  layer.set_open(true);
  host.draw(&mut DevtoolsBuild {
    is_tools: true,
    ..DevtoolsBuild::of(&mut layer)
  });

  let drawer: egui::Rect = layer.get_layout().drawer.expect("the drawer");

  assert_eq!(drawer.top(), strip.bottom(), "the drawer opens under the strip");
  assert!(
    (drawer.height() - VIEW.y * 0.4).abs() <= 2.0,
    "its share of the window: {drawer:?}"
  );

  host.draw(&mut DevtoolsBuild::of(&mut layer));

  assert_eq!(layer.get_layout().menu_bar, None, "no bar out of tools mode");
  assert_eq!(
    layer.get_layout().drawer.map(|drawer| drawer.top()),
    Some(0.0),
    "the drawer at the top without it"
  );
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
  // A window near 4K at scale 1.5, and a short one.
  let hosts: [DevtoolsHost; 3] = [
    DevtoolsHost::new(),
    DevtoolsHost::of(egui::vec2(2560.0, 1377.3), 1.5),
    DevtoolsHost::of(egui::vec2(800.0, 400.0), 1.0),
  ];

  for (index, host) in hosts.iter().enumerate() {
    for is_tools in [false, true] {
      let mut layer: DevtoolsLayer = DevtoolsLayer::default();

      layer.set_open(true);
      layer.get_console_mut().suggest(suggestions.clone());

      // egui sizes a new area on its first pass, where it stands from the next.
      let mut build: DevtoolsBuild<'_> = DevtoolsBuild {
        frame: &frame,
        is_tools,
        ..DevtoolsBuild::of(&mut layer)
      };
      let built: DevtoolsHostBuilt = (0..3)
        .map(|_| host.build(&mut build, Vec::new()))
        .last()
        .expect("three builds");
      let layout: DevtoolsLayout = layer.get_layout();
      let popup: egui::Rect = layout.suggestions.expect("the suggestions' popup");
      let drawer: egui::Rect = layout.drawer.expect("the drawer");
      let readout: egui::Rect = built.readouts.frame.expect("the frame readout");
      let case: String = format!("host {index}, tools {is_tools}: {layout:?}, readout {readout:?}");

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
  DevtoolsHost::new().build(&mut DevtoolsBuild::of(&mut layer), Vec::new());

  assert_eq!(layer.get_layout().suggestions, None);
}

#[test]
fn stands_the_readouts_in_the_work_areas_corners_under_the_strips() {
  let host: DevtoolsHost = DevtoolsHost::new();
  let frame: [String; 2] = [String::from("60 fps"), String::from("Tick 1")];
  let camera: [String; 1] = [String::from("Position 1 2 3")];
  let mut layer: DevtoolsLayer = DevtoolsLayer::default();

  assert_eq!(
    host.draw(&mut DevtoolsBuild::of(&mut layer)).readouts,
    Default::default(),
    "none without lines"
  );

  layer.set_open(true);

  let built: DevtoolsHostBuilt = host.draw(&mut DevtoolsBuild {
    frame: &frame,
    camera: &camera,
    ..DevtoolsBuild::of(&mut layer)
  });
  let drawer: egui::Rect = layer.get_layout().drawer.expect("the drawer");
  let top: egui::Rect = built.readouts.frame.expect("the frame readout");
  let bottom: egui::Rect = built.readouts.camera.expect("the camera readout");

  assert!(
    top.top() >= drawer.bottom() && top.left() < 20.0,
    "{top:?} under {drawer:?}"
  );
  assert!(
    bottom.right() <= VIEW.x && bottom.bottom() <= VIEW.y && bottom.left() > VIEW.x / 2.0,
    "{bottom:?}"
  );
}
