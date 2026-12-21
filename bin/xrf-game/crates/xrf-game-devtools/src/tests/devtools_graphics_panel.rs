use std::sync::Arc;

use xrf_renderer_contract::{RenderFrameReport, RenderMemoryReport, RenderMemorySection, RenderPassCost};
use xrf_setting_schema::{SettingField, SettingKind, SettingNumber, SettingValue};

use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panels::DevtoolsPanels;
use crate::panel::devtools_reset_button::DevtoolsResetButton;
use crate::panel::graphics::devtools_graphics_panel::DevtoolsGraphicsPanel;
use crate::panel::graphics::devtools_graphics_request::DevtoolsGraphicsRequest;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_choice::DevtoolsSettingChoice;
use crate::panel::settings::devtools_setting_reference::DevtoolsSettingReference;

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
  /// Where the resets the last frame painted stand, by the centre of each.
  resets: Vec<egui::Pos2>,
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
      create_setting("render.texture_lod", SettingValue::Whole(0), create_whole(0.0, 4.0)),
      create_setting(
        "view.shadows.resolution",
        SettingValue::Whole(2048),
        create_whole(256.0, 8192.0),
      ),
    ]);

    let context: egui::Context = egui::Context::default();

    context.all_styles_mut(|style| style.animation_time = 0.0);

    let mut drawn: Self = Self {
      context,
      panel,
      texts: Vec::new(),
      cut: Vec::new(),
      resets: Vec::new(),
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
    self.resets.clear();

    for clipped in output.shapes {
      match clipped.shape {
        egui::Shape::Text(text) => {
          let painted: egui::Rect = text.galley.rect.translate(text.pos.to_vec2());

          if painted.right() > clipped.clip_rect.right() + 0.5 {
            self.cut.push(text.galley.text().to_owned());
          }

          self.texts.push((text.galley.text().to_owned(), text.pos));
        }
        egui::Shape::Path(path) if path.points.len() == DevtoolsResetButton::RING_POINTS => {
          self.resets.push(egui::Rect::from_points(&path.points).center());
        }
        _ => {}
      }
    }
  }

  /// Returns whether the last frame painted `text`.
  fn has_text(&self, text: &str) -> bool {
    self.texts.iter().any(|(painted, _)| painted == text)
  }

  /// Clicks the one reset painted.
  fn click_reset(&mut self) {
    assert_eq!(self.resets.len(), 1, "resets painted: {:?}", self.texts);

    // `click_at` takes where a text starts.
    self.click_at(self.resets[0] - egui::vec2(4.0, 6.0));
  }

  /// Clicks painted `text`, the first painted where it is painted more than once, pressing in one frame and releasing
  /// in the next.
  fn click(&mut self, text: &str) {
    let at: Option<egui::Pos2> = self
      .texts
      .iter()
      .find(|(painted, _)| painted == text)
      .map(|(_, at)| *at);

    self.click_at(at.unwrap_or_else(|| panic!("'{text}' is not painted")));
  }

  /// Double-clicks `at`, a press or a release in each frame.
  fn double_click_at(&mut self, at: egui::Pos2) {
    self.click_at(at);
    self.click_at(at);
  }

  /// Returns where painted `text` stands.
  fn find_text(&self, text: &str) -> egui::Pos2 {
    self
      .texts
      .iter()
      .find(|(painted, _)| painted == text)
      .map_or_else(|| panic!("'{text}' is not painted: {:?}", self.texts), |(_, at)| *at)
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
fn shows_the_longest_setting_whole_in_its_control() {
  let long: &str = "anisotropic, 16 samples at most";
  let mut drawn: Drawn = Drawn::new();

  // In its window, which offers no more width than its other content took.
  drawn.windows = Some(DevtoolsPanels::default());
  drawn.panel.get_graphics_mut().set_settings(vec![
    create_setting("render.texture_lod", SettingValue::Whole(0), create_whole(0.0, 4.0)),
    create_setting(
      "render.texture_filtering",
      SettingValue::Choice(long.to_owned()),
      SettingKind::Choice {
        values: vec![String::from("bilinear"), long.to_owned()],
      },
    ),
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
fn shows_a_value_of_another_kind_than_its_schema_s_as_it_stands_and_asks_nothing_for_it() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![create_setting(
    "render.texture_lod",
    SettingValue::Choice(String::from("fast")),
    create_whole(0.0, 4.0),
  )]);
  drawn.click("Settings");
  drawn.click("fast");

  assert!(drawn.panel.get_graphics_mut().take_asked().is_empty());
}

/// Creates a setting at `path` holding `value`, which takes a value of `kind`.
fn create_setting(path: &str, value: SettingValue, kind: SettingKind) -> DevtoolsSetting {
  create_any(path, Some(value), SettingField::from(kind))
}

/// Creates a setting at `path` holding `value`, or unset for `None`, which takes a value of `kind` or none, meaning
/// `none`.
fn create_optional(path: &str, value: Option<SettingValue>, kind: SettingKind, none: &str) -> DevtoolsSetting {
  create_any(
    path,
    value,
    SettingField {
      none: Some(none.to_owned()),
      ..SettingField::from(kind)
    },
  )
}

/// Creates a setting at `path` holding `value`, its reference's too, that takes what `field` says, a choice's words
/// labelled as they are.
fn create_any(path: &str, value: Option<SettingValue>, field: SettingField) -> DevtoolsSetting {
  let choices: Vec<DevtoolsSettingChoice> = match &field.kind {
    SettingKind::Choice { values } => values.iter().map(|word| create_choice(word, word)).collect(),
    _ => Vec::new(),
  };

  DevtoolsSetting {
    path: path.to_owned(),
    reference: create_reference(value.clone()),
    value,
    field,
    choices,
  }
}

/// Creates the high preset's `value`, as a setting resets to.
fn create_reference(value: Option<SettingValue>) -> DevtoolsSettingReference {
  DevtoolsSettingReference {
    label: String::from("High preset"),
    value,
  }
}

/// Creates a choice of `word` shown as `label`.
fn create_choice(word: &str, label: &str) -> DevtoolsSettingChoice {
  DevtoolsSettingChoice {
    word: word.to_owned(),
    label: label.to_owned(),
  }
}

/// Returns the kind of a whole number between `min` and `max`.
fn create_whole(min: f32, max: f32) -> SettingKind {
  SettingKind::Number(SettingNumber {
    min,
    max,
    is_integer: true,
    recommended: None,
    wasted_above: None,
  })
}

/// Returns a setting request for `value` at `path`.
fn ask_setting(path: &str, value: SettingValue) -> DevtoolsGraphicsRequest {
  DevtoolsGraphicsRequest::Setting {
    path: path.to_owned(),
    value: Some(value),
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
    create_optional(
      "render.frame_rate.limit",
      Some(SettingValue::Whole(60)),
      create_limit(),
      "no limit",
    ),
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
    [ask_setting(
      "render.frame_rate.background_limit",
      SettingValue::Whole(360)
    )]
  );
}

#[test]
fn offers_an_optional_choice_s_none_word_first_and_unsets_it_when_picked() {
  let backend = |value: Option<&str>| {
    create_optional(
      "render.backend",
      value.map(|word| SettingValue::Choice(word.to_owned())),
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
    [ask_setting(
      "render.backend",
      SettingValue::Choice(String::from("vulkan"))
    )]
  );
}

#[test]
fn adds_a_list_entry_like_its_last_up_to_its_most_and_takes_the_last_away_down_to_its_least() {
  let cascades = |value: &[f32]| {
    create_setting(
      "view.shadows.cascades",
      SettingValue::List(value.to_vec()),
      SettingKind::List {
        min: 1.0,
        max: 2000.0,
        least: 1,
        most: 3,
      },
    )
  };
  let mut drawn: Drawn = Drawn::new();

  drawn
    .panel
    .get_graphics_mut()
    .set_settings(vec![cascades(&[20.0, 40.5])]);
  drawn.click("Settings");

  assert!(
    drawn.has_text("20") && drawn.has_text("40.5"),
    "a value per entry: {:?}",
    drawn.texts
  );

  drawn.click("+");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting(
      "view.shadows.cascades",
      SettingValue::List(vec![20.0, 40.5, 40.5])
    )]
  );

  drawn.click("-");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("view.shadows.cascades", SettingValue::List(vec![20.0]))]
  );

  drawn
    .panel
    .get_graphics_mut()
    .set_settings(vec![cascades(&[20.0, 40.0, 160.0])]);
  drawn.run(Vec::new());

  assert!(!drawn.has_text("+"), "a full list adds no more");

  drawn.panel.get_graphics_mut().set_settings(vec![cascades(&[20.0])]);
  drawn.run(Vec::new());

  assert!(!drawn.has_text("-"), "nor takes one away at its least");

  drawn.panel.get_graphics_mut().set_settings(vec![create_setting(
    "view.corrections.grading",
    SettingValue::List(vec![0.5, 0.25, 0.0]),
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
fn resets_a_setting_of_any_kind_to_its_preset_s_value_and_offers_it_only_where_they_differ() {
  let changed = |path: &str, value: SettingValue, preset: Option<SettingValue>, kind: SettingKind| DevtoolsSetting {
    reference: create_reference(preset),
    ..create_setting(path, value, kind)
  };
  let list: SettingKind = SettingKind::List {
    min: 1.0,
    max: 2000.0,
    least: 1,
    most: 3,
  };
  let limit: DevtoolsSetting = DevtoolsSetting {
    reference: create_reference(None),
    ..create_optional(
      "render.frame_rate.limit",
      Some(SettingValue::Whole(60)),
      create_limit(),
      "no limit",
    )
  };
  let cases: [(DevtoolsSetting, DevtoolsGraphicsRequest); 4] = [
    (
      changed(
        "view.shadows.resolution",
        SettingValue::Whole(4096),
        Some(SettingValue::Whole(2048)),
        create_whole(256.0, 8192.0),
      ),
      ask_setting("view.shadows.resolution", SettingValue::Whole(2048)),
    ),
    (
      changed(
        "render.is_vsync",
        SettingValue::Flag(false),
        Some(SettingValue::Flag(true)),
        SettingKind::Flag,
      ),
      ask_setting("render.is_vsync", SettingValue::Flag(true)),
    ),
    (
      changed(
        "view.shadows.cascades",
        SettingValue::List(vec![20.0]),
        Some(SettingValue::List(vec![20.0, 40.0])),
        list,
      ),
      ask_setting("view.shadows.cascades", SettingValue::List(vec![20.0, 40.0])),
    ),
    (limit, ask_unset("render.frame_rate.limit")),
  ];
  let mut drawn: Drawn = Drawn::new();

  drawn.click("Settings");

  assert!(drawn.resets.is_empty(), "both settings hold their preset's value");

  for (setting, asked) in cases {
    let path: String = setting.path.clone();
    let kept: DevtoolsSetting = DevtoolsSetting {
      reference: create_reference(setting.value.clone()),
      ..setting.clone()
    };

    drawn.panel.get_graphics_mut().set_settings(vec![kept]);
    drawn.run(Vec::new());
    drawn.run(Vec::new());

    let kept: Vec<egui::Pos2> = drawn.texts.iter().map(|(_, at)| *at).collect();

    assert!(drawn.resets.is_empty(), "{path}");

    drawn.panel.get_graphics_mut().set_settings(vec![setting]);
    drawn.run(Vec::new());
    drawn.run(Vec::new());

    assert!(
      drawn.texts.iter().map(|(_, at)| *at).eq(kept),
      "{path}: nothing moves as the reset comes"
    );

    drawn.click_reset();

    assert_eq!(drawn.panel.get_graphics_mut().take_asked(), [asked]);
  }
}

#[test]
fn a_double_click_on_a_slider_s_rail_resets_it_and_one_on_its_value_types_it() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![DevtoolsSetting {
    reference: create_reference(Some(SettingValue::Whole(2048))),
    ..create_setting(
      "view.shadows.resolution",
      SettingValue::Whole(4096),
      create_whole(256.0, 8192.0),
    )
  }]);
  drawn.click("Settings");
  drawn.run(Vec::new());

  let value: egui::Pos2 = drawn.find_text("4096");

  // Straight after the click that opened the section, which egui counts with these two.
  drawn.double_click_at(value - egui::vec2(24.0, 0.0));

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked().last(),
    Some(&ask_setting("view.shadows.resolution", SettingValue::Whole(2048)))
  );

  drawn.run(Vec::new());
  drawn.double_click_at(value);

  assert!(
    drawn.panel.get_graphics_mut().take_asked().is_empty(),
    "the value box takes its own clicks"
  );
}

#[test]
fn a_double_click_on_a_rail_unsets_a_setting_its_preset_leaves_unset() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![DevtoolsSetting {
    reference: create_reference(None),
    ..create_optional(
      "render.frame_rate.limit",
      Some(SettingValue::Whole(60)),
      create_limit(),
      "no limit",
    )
  }]);
  drawn.click("Settings");
  drawn.run(Vec::new());

  let value: egui::Pos2 = drawn.find_text("60");

  drawn.double_click_at(value - egui::vec2(24.0, 0.0));

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked().last(),
    Some(&ask_unset("render.frame_rate.limit"))
  );
}

#[test]
fn offers_a_reset_between_two_choices_shown_by_one_name() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![DevtoolsSetting {
    reference: create_reference(Some(SettingValue::Choice(String::from("10de:2c02")))),
    choices: vec![
      create_choice("10de:2684", "NVIDIA GeForce"),
      create_choice("10de:2c02", "NVIDIA GeForce"),
    ],
    ..create_setting(
      "render.gpu",
      SettingValue::Choice(String::from("10de:2684")),
      SettingKind::Supplied {
        list: String::from("gpus"),
      },
    )
  }]);
  drawn.click("Settings");
  drawn.run(Vec::new());
  drawn.click_reset();

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting(
      "render.gpu",
      SettingValue::Choice(String::from("10de:2c02"))
    )]
  );
}

#[test]
fn a_reset_clicked_while_its_value_is_typed_sends_the_reset_alone() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![DevtoolsSetting {
    reference: create_reference(Some(SettingValue::Whole(2048))),
    ..create_setting(
      "view.shadows.resolution",
      SettingValue::Whole(4096),
      create_whole(256.0, 8192.0),
    )
  }]);
  drawn.click("Settings");
  drawn.run(Vec::new());
  drawn.click("4096");
  drawn.run(vec![egui::Event::Text(String::from("512"))]);
  drawn.click_reset();
  drawn.run(Vec::new());
  drawn.run(Vec::new());

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("view.shadows.resolution", SettingValue::Whole(2048))]
  );
}

#[test]
fn asks_for_a_flag_switched_and_a_choice_picked_by_its_label_as_its_word() {
  let mut drawn: Drawn = Drawn::new();
  let transform: DevtoolsSetting = DevtoolsSetting {
    choices: vec![
      create_choice("engine", "engine"),
      create_choice("pbrNeutral", "pbr_neutral"),
    ],
    ..create_setting(
      "view.display_transform",
      SettingValue::Choice(String::from("engine")),
      SettingKind::Choice {
        values: vec![String::from("engine"), String::from("pbrNeutral")],
      },
    )
  };

  drawn.panel.get_graphics_mut().set_settings(vec![
    create_setting("render.is_vsync", SettingValue::Flag(false), SettingKind::Flag),
    transform,
  ]);
  drawn.click("Settings");
  drawn.click("false");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("render.is_vsync", SettingValue::Flag(true))]
  );
  assert!(!drawn.has_text("pbr_neutral"), "the list is shut until clicked");

  drawn.click("engine");
  drawn.run(Vec::new());

  assert!(!drawn.has_text("pbrNeutral"), "each by its label: {:?}", drawn.texts);

  drawn.click("pbr_neutral");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting(
      "view.display_transform",
      SettingValue::Choice(String::from("pbrNeutral"))
    )]
  );
}

#[test]
fn lists_a_supplied_choice_once_its_host_lists_its_words_and_shows_it_as_text_before() {
  let gpu = |choices: Vec<DevtoolsSettingChoice>| DevtoolsSetting {
    path: String::from("render.gpu"),
    value: Some(SettingValue::Choice(String::from("10de:2684"))),
    reference: create_reference(None),
    field: SettingField {
      none: Some(String::from("the one the backend picks")),
      ..SettingField::from(SettingKind::Supplied {
        list: String::from("gpus"),
      })
    },
    choices,
  };
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![gpu(Vec::new())]);
  drawn.click("Settings");
  drawn.click("10de:2684");
  drawn.run(Vec::new());

  assert!(
    !drawn.has_text("the one the backend picks"),
    "no list to open before its words come: {:?}",
    drawn.texts
  );

  drawn.panel.get_graphics_mut().set_settings(vec![gpu(vec![
    create_choice("10de:2684", "RTX 4090 (10de:2684)"),
    create_choice("8086:a780", "UHD 770 (8086:a780)"),
  ])]);
  drawn.run(Vec::new());
  drawn.click("RTX 4090 (10de:2684)");
  drawn.run(Vec::new());
  drawn.click_top("UHD 770 (8086:a780)");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting(
      "render.gpu",
      SettingValue::Choice(String::from("8086:a780"))
    )]
  );
}

#[test]
fn asks_for_a_number_once_its_slider_is_released_held_to_its_bounds() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![create_setting(
    "render.texture_lod",
    SettingValue::Whole(3),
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
    [ask_setting("render.texture_lod", SettingValue::Whole(1))]
  );
}

#[test]
fn offers_an_optional_flag_s_none_word_first_and_then_on_and_off() {
  let capture = |value: Option<bool>| {
    create_optional(
      "render.is_captured",
      value.map(SettingValue::Flag),
      SettingKind::Flag,
      "as the backend does",
    )
  };
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![capture(None)]);
  drawn.click("Settings");
  drawn.click("as the backend does");
  drawn.run(Vec::new());
  drawn.click_top("false");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting("render.is_captured", SettingValue::Flag(false))]
  );

  drawn.panel.get_graphics_mut().set_settings(vec![capture(Some(true))]);
  drawn.run(Vec::new());
  drawn.click("true");
  drawn.run(Vec::new());
  drawn.click_top("as the backend does");

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_unset("render.is_captured")]
  );
}

#[test]
fn asks_for_a_list_with_the_entry_dragged_once_it_is_released() {
  let mut drawn: Drawn = Drawn::new();

  drawn.panel.get_graphics_mut().set_settings(vec![create_setting(
    "view.shadows.cascades",
    SettingValue::List(vec![20.0, 40.0]),
    SettingKind::List {
      min: 0.0,
      max: 400.0,
      least: 1,
      most: 3,
    },
  )]);
  drawn.click("Settings");
  drawn.run(Vec::new());

  let from: egui::Pos2 = drawn.find_text("40") + egui::vec2(4.0, 6.0);
  let to: egui::Pos2 = from + egui::vec2(100.0, 0.0);
  let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
    pos,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  drawn.run(vec![egui::Event::PointerMoved(from), button(from, true)]);
  drawn.run(vec![egui::Event::PointerMoved(to)]);
  drawn.run(Vec::new());

  assert!(
    drawn.has_text("20") && !drawn.has_text("40"),
    "only the entry held shows its dragged value: {:?}",
    drawn.texts
  );
  assert!(
    drawn.panel.get_graphics_mut().take_asked().is_empty(),
    "nothing is asked while it is held"
  );

  drawn.run(vec![button(to, false)]);

  assert_eq!(
    drawn.panel.get_graphics_mut().take_asked(),
    [ask_setting(
      "view.shadows.cascades",
      SettingValue::List(vec![20.0, 140.0])
    )]
  );
}
