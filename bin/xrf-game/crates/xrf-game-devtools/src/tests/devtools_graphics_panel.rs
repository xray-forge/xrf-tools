use std::sync::Arc;

use xrf_renderer_contract::{RenderFrameReport, RenderMemoryReport, RenderMemorySection, RenderPassCost};
use xrf_setting_schema::{SettingField, SettingKind, SettingNumber};

use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panels::DevtoolsPanels;
use crate::panel::graphics::devtools_graphics_panel::DevtoolsGraphicsPanel;
use crate::panel::graphics::devtools_graphics_request::DevtoolsGraphicsRequest;
use crate::panel::settings::devtools_setting::DevtoolsSetting;

/// Screen tall enough for every open section, since egui paints only visible content.
const SCREEN: egui::Vec2 = egui::vec2(1600.0, 4000.0);

/// Sections initially closed, by header name.
const SHUT_SECTIONS: [&str; 8] = [
  "Main thread",
  "Encode groups",
  "Passes",
  "Sizes",
  "Counts",
  "Memory",
  "Render graph",
  "Settings",
];

/// Panel drawn frame by frame in its own context, as the layer draws it in a window.
struct Drawn {
  context: egui::Context,
  panel: DevtoolsGraphicsPanel,
  /// Texts the last frame painted, with positions.
  texts: Vec<(String, egui::Pos2)>,
  /// Texts the last frame painted beyond their clip.
  cut: Vec<String>,
  /// Panel windows when drawn as the layer draws it; `None` draws directly on screen.
  windows: Option<DevtoolsPanels>,
}

impl Drawn {
  /// Creates the panel over a memory report, untimed passes and two settings, drawn once.
  fn new() -> Self {
    let mut panel: DevtoolsGraphicsPanel = DevtoolsGraphicsPanel::default();
    let graphics = panel.get_graphics_mut();

    graphics.set_report(Some(Arc::new(RenderFrameReport {
      memory: RenderMemoryReport {
        used: Some(3 << 30),
        sections: vec![RenderMemorySection {
          name: String::from("Shadow atlas"),
          bytes: 256 << 20,
          count: 1,
        }],
        ..RenderMemoryReport::default()
      },
      ..RenderFrameReport::default()
    })));
    graphics.set_settings(vec![
      DevtoolsSetting {
        path: String::from("render.texture_lod"),
        value: Some(String::from("0")),
        field: None,
      },
      DevtoolsSetting {
        path: String::from("view.shadows.resolution"),
        value: Some(String::from("2048")),
        field: None,
      },
    ]);

    let context: egui::Context = egui::Context::default();

    context.all_styles_mut(|style| style.animation_time = 0.0);

    let mut drawn: Self = Self {
      context,
      panel,
      texts: Vec::new(),
      cut: Vec::new(),
      windows: None,
    };

    drawn.run(Vec::new());
    drawn
  }

  /// Draws one frame with `events`, keeping the painted texts.
  fn run(&mut self, events: Vec<egui::Event>) {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      events,
      ..egui::RawInput::default()
    };
    let panel: &mut DevtoolsGraphicsPanel = &mut self.panel;
    let windows: &mut Option<DevtoolsPanels> = &mut self.windows;
    let mut output: egui::FullOutput = self.context.run_ui(input, |ui| match windows {
      Some(windows) => windows.show(
        ui.ctx(),
        egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN),
        &mut [panel],
      ),
      None => panel.show(ui),
    });

    output.textures_delta.clear();
    self.texts.clear();
    self.cut.clear();

    for clipped in output.shapes {
      if let egui::Shape::Text(text) = clipped.shape {
        let painted: egui::Rect = text.galley.rect.translate(text.pos.to_vec2());

        if painted.right() > clipped.clip_rect.right() + 0.5 {
          self.cut.push(text.galley.text().to_owned());
        }

        self.texts.push((text.galley.text().to_owned(), text.pos));
      }
    }
  }

  /// Returns whether a panel field has the keyboard after the last frame.
  fn has_keyboard(&self) -> bool {
    self.context.memory(|memory| memory.focused().is_some())
  }

  /// Returns whether the last frame painted `text`.
  fn has_text(&self, text: &str) -> bool {
    self.texts.iter().any(|(painted, _)| painted == text)
  }

  /// Clicks painted `text`, the first painted where it is painted more than once, pressing in one frame and releasing in
  /// the next.
  fn click(&mut self, text: &str) {
    let at: Option<egui::Pos2> = self
      .texts
      .iter()
      .find(|(painted, _)| painted == text)
      .map(|(_, at)| *at);

    self.click_at(at.unwrap_or_else(|| panic!("'{text}' is not painted")));
  }

  /// Clicks painted `text`, the last painted, on top, where it is painted more than once: an open list's entry over
  /// the button naming it.
  fn click_top(&mut self, text: &str) {
    let at: Option<egui::Pos2> = self
      .texts
      .iter()
      .rev()
      .find(|(painted, _)| painted == text)
      .map(|(_, at)| *at);

    self.click_at(at.unwrap_or_else(|| panic!("'{text}' is not painted")));
  }

  /// Clicks the text painted at `painted`, pressing in one frame and releasing in the next.
  fn click_at(&mut self, painted: egui::Pos2) {
    let at: egui::Pos2 = painted + egui::vec2(4.0, 6.0);
    let button = |pressed: bool| egui::Event::PointerButton {
      pos: at,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.run(vec![egui::Event::PointerMoved(at), button(true)]);
    self.run(vec![button(false)]);
  }

  /// Presses and releases `key` in one frame.
  fn press(&mut self, key: egui::Key) {
    let event = |pressed: bool| egui::Event::Key {
      key,
      physical_key: Some(key),
      pressed,
      repeat: false,
      modifiers: egui::Modifiers::NONE,
    };

    self.run(vec![event(true), event(false)]);
  }
}

#[test]
fn opens_with_the_strip_and_the_phases_and_shows_each_section_its_header_opens() {
  let mut drawn: Drawn = Drawn::new();

  assert!(drawn.has_text("No frame reported yet"), "the strip's line shows");
  assert!(drawn.has_text("phase             ms"), "the phases' header shows");
  assert!(!drawn.has_text("Pass timing is off"), "the passes are shut");

  for section in SHUT_SECTIONS {
    drawn.click(section);
  }

  assert!(drawn.has_text("Pass timing is off"));
  assert!(drawn.has_text("Shadow atlas  256.0      1"));
  assert!(drawn.has_text("view.shadows.resolution"));
  assert!(drawn.has_text("process used         3072.0"));
  assert!(
    drawn.has_text("No iteration timed yet"),
    "the main thread's table, empty until filled"
  );

  drawn.click("Phases");

  assert!(!drawn.has_text("phase            ms"), "a header shuts its section");
  assert!(
    drawn.panel.get_graphics_mut().take_asked().is_empty(),
    "drawing and opening ask nothing of the settings"
  );
}

#[test]
fn asks_for_the_passes_timed_as_its_switch_is_clicked() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Passes");
  drawn.click("time each pass on the GPU");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [DevtoolsGraphicsRequest::GpuTimed { is_timed: true }]
  );

  // The switch shows what the game's settings hold, and the passes once a report times them.
  let graphics = drawn.panel.get_graphics_mut();

  graphics.set_gpu_timed(true);
  graphics.set_report(Some(Arc::new(RenderFrameReport {
    is_gpu_timed: true,
    passes: vec![
      RenderPassCost {
        name: String::from("sky"),
        gpu_time: 0.2,
      },
      RenderPassCost {
        name: String::from("gbuffer"),
        gpu_time: 3.1,
      },
    ],
    ..RenderFrameReport::default()
  })));
  drawn.run(Vec::new());

  assert!(!drawn.has_text("Pass timing is off"));
  assert!(drawn.has_text("gbuffer    3.10"), "the dearest pass first");
  assert!(drawn.has_text("sky        0.20"));
}

#[test]
fn asks_for_a_setting_typed_into_its_field_once_enter_is_pressed() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Settings");
  drawn.click("2048");

  assert!(drawn.has_keyboard(), "the clicked field has the keyboard");

  drawn.press(egui::Key::End);

  for _ in 0..4 {
    drawn.press(egui::Key::Backspace);
  }

  // Its outer spaces go, as the console's line drops them.
  drawn.run(vec![egui::Event::Text(String::from(" 1024 "))]);

  assert!(
    drawn.panel.get_graphics_mut().take_asked().is_empty(),
    "nothing is asked while typing"
  );

  drawn.press(egui::Key::Enter);

  assert!(!drawn.has_keyboard(), "Enter gives the keyboard back");
  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [DevtoolsGraphicsRequest::Setting {
      path: String::from("view.shadows.resolution"),
      value: Some(String::from("1024")),
    }]
  );
}

#[test]
fn shows_the_longest_setting_whole_in_its_field() {
  let long: &str = "anisotropic, 16 samples at most";
  let mut drawn: Drawn = Drawn::new();

  // In its window, which offers no more width than its other content took.
  drawn.windows = Some(DevtoolsPanels::default());
  drawn.panel.get_graphics_mut().set_settings(vec![
    DevtoolsSetting {
      path: String::from("render.texture_lod"),
      value: Some(String::from("0")),
      field: None,
    },
    DevtoolsSetting {
      path: String::from("render.texture_filtering"),
      value: Some(String::from(long)),
      field: None,
    },
  ]);

  // egui lays a new window out over its first builds.
  for _ in 0..4 {
    drawn.run(Vec::new());
  }

  drawn.click("Settings");
  drawn.run(Vec::new());

  assert!(drawn.has_text(long), "{:?}", drawn.texts);
  assert!(!drawn.cut.iter().any(|cut| cut == long), "cut: {:?}", drawn.cut);
}

#[test]
fn asks_nothing_for_a_field_emptied_and_entered() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Settings");
  drawn.click("2048");
  drawn.press(egui::Key::End);

  for _ in 0..4 {
    drawn.press(egui::Key::Backspace);
  }

  drawn.press(egui::Key::Enter);

  assert!(!drawn.has_keyboard());
  assert!(drawn.panel.get_graphics_mut().take_asked().is_empty());
}

#[test]
fn types_no_more_once_the_field_is_no_longer_drawn() {
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Settings");
  drawn.click("2048");
  drawn.run(vec![egui::Event::Text(String::from("4"))]);

  assert!(drawn.has_keyboard());

  // Its section shut: the field is not drawn, so the console's line may take the keyboard back.
  drawn.click("Settings");

  assert!(!drawn.has_keyboard(), "a shut section types no more");

  // Its setting gone from the list while typed into.
  drawn.click("Settings");
  drawn.click("2048");

  assert!(drawn.has_keyboard());

  drawn.panel.get_graphics_mut().set_settings(vec![DevtoolsSetting {
    path: String::from("render.texture_lod"),
    value: Some(String::from("0")),
    field: None,
  }]);
  drawn.run(Vec::new());

  assert!(!drawn.has_keyboard(), "a setting gone types no more");
  assert!(drawn.panel.get_graphics_mut().take_asked().is_empty());
}

/// Creates a setting at `path` holding `value`, which takes a value of `kind`.
fn create_setting(path: &str, value: &str, kind: SettingKind) -> DevtoolsSetting {
  DevtoolsSetting {
    path: path.to_owned(),
    value: Some(value.to_owned()),
    field: Some(SettingField::from(kind)),
  }
}

/// Creates a setting at `path` holding `value`, or unset for `None`, which takes a value of `kind` or none, meaning
/// `none`.
fn create_optional(path: &str, value: Option<&str>, kind: SettingKind, none: &str) -> DevtoolsSetting {
  DevtoolsSetting {
    path: path.to_owned(),
    value: value.map(str::to_owned),
    field: Some(SettingField {
      none: Some(none.to_owned()),
      ..SettingField::from(kind)
    }),
  }
}

/// Returns a setting request for `value` at `path`.
fn ask_setting(path: &str, value: &str) -> DevtoolsGraphicsRequest {
  DevtoolsGraphicsRequest::Setting {
    path: path.to_owned(),
    value: Some(value.to_owned()),
  }
}

/// Returns a request unsetting the setting at `path`.
fn ask_unset(path: &str) -> DevtoolsGraphicsRequest {
  DevtoolsGraphicsRequest::Setting {
    path: path.to_owned(),
    value: None,
  }
}

/// Returns a frame-rate limit's kind: a whole number of frames a second up to 360.
fn create_limit() -> SettingKind {
  SettingKind::Number(SettingNumber {
    min: 0.0,
    max: 360.0,
    is_integer: true,
    recommended: None,
    wasted_above: None,
  })
}

#[test]
fn unsets_an_optional_number_by_its_none_box_and_sets_it_back_at_its_loosest() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![
    create_optional("render.frame_rate.limit", Some("60"), create_limit(), "no limit"),
    create_optional(
      "render.frame_rate.background_limit",
      None,
      create_limit(),
      "the foreground limit",
    ),
  ]);
  drawn.click("Settings");

  assert!(
    drawn.has_text("60"),
    "a set number shows on its slider: {:?}",
    drawn.texts
  );
  assert!(
    drawn.has_text("360"),
    "an unset number's greyed slider shows what unticking sets: {:?}",
    drawn.texts
  );

  drawn.click("no limit");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_unset("render.frame_rate.limit")]
  );

  drawn.click("the foreground limit");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("render.frame_rate.background_limit", "360")]
  );
}

#[test]
fn offers_an_optional_choice_s_none_word_first_and_unsets_it_when_picked() {
  let backend = |value: Option<&str>| {
    create_optional(
      "render.backend",
      value,
      SettingKind::Choice {
        values: vec![String::from("vulkan"), String::from("metal")],
      },
      "the first that starts",
    )
  };
  let mut drawn: Drawn = Drawn::new();

  drawn
    .panel
    .get_graphics_mut()
    .set_settings(vec![backend(Some("metal"))]);
  drawn.click("Settings");
  drawn.click("metal");
  drawn.run(Vec::new());
  drawn.click_top("the first that starts");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_unset("render.backend")]
  );

  drawn.panel.get_graphics_mut().set_settings(vec![backend(None)]);
  drawn.run(Vec::new());

  assert!(drawn.has_text("the first that starts"), "unset, it shows its none word");

  drawn.click("the first that starts");
  drawn.run(Vec::new());
  drawn.click_top("the first that starts");

  assert!(
    drawn.panel.get_graphics_mut().take_asked().is_empty(),
    "none picked while unset asks nothing"
  );

  drawn.click("the first that starts");
  drawn.run(Vec::new());
  drawn.click_top("vulkan");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("render.backend", "vulkan")]
  );
}

#[test]
fn adds_a_list_entry_like_its_last_up_to_its_most_and_takes_the_last_away_down_to_its_least() {
  let cascades = |value: &str| {
    create_setting(
      "view.shadows.cascades",
      value,
      SettingKind::List {
        min: 1.0,
        max: 2000.0,
        least: 1,
        most: 3,
      },
    )
  };
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![cascades("20, 40.5")]);
  drawn.click("Settings");

  assert!(
    drawn.has_text("20") && drawn.has_text("40.5"),
    "a value per entry: {:?}",
    drawn.texts
  );

  drawn.click("+");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("view.shadows.cascades", "20, 40.5, 40.5")]
  );

  drawn.click("-");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("view.shadows.cascades", "20")]
  );

  drawn
    .panel
    .get_graphics_mut()
    .set_settings(vec![cascades("20, 40, 160")]);
  drawn.run(Vec::new());

  assert!(!drawn.has_text("+"), "a full list adds no more");

  drawn.panel.get_graphics_mut().set_settings(vec![cascades("20")]);
  drawn.run(Vec::new());

  assert!(!drawn.has_text("-"), "nor takes one away at its least");

  drawn.panel.get_graphics_mut().set_settings(vec![create_setting(
    "view.corrections.grading",
    "0.5, 0.25, 0",
    SettingKind::List {
      min: 0.0,
      max: 1.0,
      least: 3,
      most: 3,
    },
  )]);
  drawn.run(Vec::new());

  assert!(
    drawn.has_text("0.250") && !drawn.has_text("+") && !drawn.has_text("-"),
    "a list that holds its count, as a colour's channels, only has its values: {:?}",
    drawn.texts
  );
}

#[test]
fn asks_for_a_flag_switched_and_a_choice_picked_from_its_list() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![
    create_setting("render.is_vsync", "false", SettingKind::Flag),
    create_setting(
      "view.display_transform",
      "engine",
      SettingKind::Choice {
        values: vec![String::from("engine"), String::from("pbr_neutral")],
      },
    ),
  ]);
  drawn.click("Settings");
  drawn.click("false");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("render.is_vsync", "true")]
  );
  assert!(!drawn.has_text("pbr_neutral"), "the list is shut until clicked");

  drawn.click("engine");
  drawn.run(Vec::new());
  drawn.click("pbr_neutral");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("view.display_transform", "pbr_neutral")]
  );
}

#[test]
fn asks_for_a_number_once_its_slider_is_released_held_to_its_bounds() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![create_setting(
    "render.texture_lod",
    "3",
    SettingKind::Number(SettingNumber {
      min: 1.0,
      max: 4.0,
      is_integer: true,
      recommended: None,
      wasted_above: None,
    }),
  )]);
  drawn.click("Settings");

  // The slider's rail ends just before its value; dragged from there to far past its least end.
  let value: egui::Pos2 = drawn
    .texts
    .iter()
    .find(|(painted, _)| painted == "3")
    .map(|(_, at)| *at)
    .expect("the slider's value is painted");
  let from: egui::Pos2 = value + egui::vec2(-12.0, 6.0);
  let to: egui::Pos2 = egui::pos2(0.0, from.y);
  let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
    pos,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  drawn.run(vec![egui::Event::PointerMoved(from), button(from, true)]);
  drawn.run(vec![egui::Event::PointerMoved(from + egui::vec2(-20.0, 0.0))]);
  drawn.run(vec![egui::Event::PointerMoved(to)]);

  assert!(
    drawn.panel.get_graphics_mut().take_asked().is_empty(),
    "nothing is asked while dragged"
  );
  assert!(
    drawn.has_text("1"),
    "the held value shows while dragged: {:?}",
    drawn.texts
  );

  drawn.run(vec![button(to, false)]);

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("render.texture_lod", "1")]
  );
}
