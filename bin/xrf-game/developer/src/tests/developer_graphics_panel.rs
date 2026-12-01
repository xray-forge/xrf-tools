use std::sync::Arc;

use xrf_renderer::{RenderFrameReport, RenderMemoryReport, RenderMemorySection, RenderPassCost};

use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panels::DeveloperPanels;
use crate::panel::graphics::developer_graphics_ask::DeveloperGraphicsAsk;
use crate::panel::graphics::developer_graphics_panel::DeveloperGraphicsPanel;
use crate::panel::graphics::developer_setting::DeveloperSetting;

/// A screen tall enough to show every section open, as egui paints only what is in view.
const SCREEN: egui::Vec2 = egui::vec2(1600.0, 4000.0);

/// The sections shut at first, as their headers name them.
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

/// The panel drawn into its own egui context, frame by frame, as the layer draws it into a window.
struct Drawn {
  context: egui::Context,
  panel: DeveloperGraphicsPanel,
  /// The texts the last frame painted and where.
  texts: Vec<(String, egui::Pos2)>,
  /// The texts the last frame painted reaching past what clips them.
  cut: Vec<String>,
  /// The panels' windows, where the panel is drawn as the layer draws it; none draws it straight on the screen.
  windows: Option<DeveloperPanels>,
}

impl Drawn {
  /// The panel over a report of memory, its passes untimed, and two settings, drawn once.
  fn new() -> Self {
    let mut panel: DeveloperGraphicsPanel = DeveloperGraphicsPanel::default();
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
      DeveloperSetting {
        path: String::from("render.texture_lod"),
        value: String::from("0"),
      },
      DeveloperSetting {
        path: String::from("view.shadows.resolution"),
        value: String::from("2048"),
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

  /// Draws one frame given `events`, keeping the texts it painted.
  fn run(&mut self, events: Vec<egui::Event>) {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      events,
      ..egui::RawInput::default()
    };
    let panel: &mut DeveloperGraphicsPanel = &mut self.panel;
    let windows: &mut Option<DeveloperPanels> = &mut self.windows;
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

  /// Whether a field of the panel has the keyboard, as egui holds it after the last frame.
  fn has_keyboard(&self) -> bool {
    self.context.memory(|memory| memory.focused().is_some())
  }

  /// Whether the last frame painted `text`.
  fn has_text(&self, text: &str) -> bool {
    self.texts.iter().any(|(painted, _)| painted == text)
  }

  /// Clicks the text `text` the last frame painted, pressed in one frame and let go in the next.
  fn click(&mut self, text: &str) {
    let at: egui::Pos2 = self
      .texts
      .iter()
      .find(|(painted, _)| painted == text)
      .map(|(_, at)| *at + egui::vec2(4.0, 6.0))
      .unwrap_or_else(|| panic!("'{text}' is not painted"));
    let button = |pressed: bool| egui::Event::PointerButton {
      pos: at,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.run(vec![egui::Event::PointerMoved(at), button(true)]);
    self.run(vec![button(false)]);
  }

  /// Presses `key` and lets it go in one frame.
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
  assert!(drawn.has_text("phase            ms"), "the phases' header shows");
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
    [DeveloperGraphicsAsk::GpuTimed { is_timed: true }]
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
    [DeveloperGraphicsAsk::Setting(DeveloperSetting {
      path: String::from("view.shadows.resolution"),
      value: String::from("1024"),
    })]
  );
}

#[test]
fn shows_the_longest_setting_whole_in_its_field() {
  let long: &str = "anisotropic, 16 samples at most";
  let mut drawn: Drawn = Drawn::new();

  // In its window, which offers no more width than its other content took.
  drawn.windows = Some(DeveloperPanels::default());
  drawn.panel.get_graphics_mut().set_settings(vec![
    DeveloperSetting {
      path: String::from("render.texture_lod"),
      value: String::from("0"),
    },
    DeveloperSetting {
      path: String::from("render.texture_filtering"),
      value: String::from(long),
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

  drawn.panel.get_graphics_mut().set_settings(vec![DeveloperSetting {
    path: String::from("render.texture_lod"),
    value: String::from("0"),
  }]);
  drawn.run(Vec::new());

  assert!(!drawn.has_keyboard(), "a setting gone types no more");
  assert!(drawn.panel.get_graphics_mut().take_asked().is_empty());
}
