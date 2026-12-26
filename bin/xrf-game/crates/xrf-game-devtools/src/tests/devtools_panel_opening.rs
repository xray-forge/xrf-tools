use crate::panel::alife::devtools_alife_panel::DevtoolsAlifePanel;
use crate::panel::audio::devtools_audio_panel::DevtoolsAudioPanel;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_panels::DevtoolsPanels;
use crate::panel::graphics::devtools_frame_strip::DevtoolsFrameStrip;
use crate::panel::graphics::devtools_graphics_panel::DevtoolsGraphicsPanel;
use crate::panel::inspector::devtools_inspector_panel::DevtoolsInspectorPanel;
use crate::panel::weather::devtools_weather_panel::DevtoolsWeatherPanel;
use crate::tests::devtools_panel_width::{FREE, SCREEN, create_alife, create_audio};

/// Builds each test step keeps panels open, beyond egui's new-window layout frames.
const BUILDS: usize = 6;

/// Pixels per point, as a 4K window at 150 %.
const SCALE: f32 = 1.5;

/// Moves in the bridge's `drag`: 300 ms at one move per 25 ms.
const DRAG_MOVES: usize = 12;

struct Opening {
  context: egui::Context,
  windows: DevtoolsPanels,
  graphics: DevtoolsGraphicsPanel,
  alife: DevtoolsAlifePanel,
  weather: DevtoolsWeatherPanel,
  inspector: DevtoolsInspectorPanel,
  audio: DevtoolsAudioPanel,
  texts: Vec<(String, egui::Rect)>,
  /// Row order: opening order, and the order of kinds within one build.
  row: Vec<DevtoolsPanelKind>,
  faults: Vec<String>,
  built: usize,
  scale: f32,
}

impl Opening {
  fn new() -> Self {
    Self::at_scale(SCALE)
  }

  fn at_scale(scale: f32) -> Self {
    let mut audio: DevtoolsAudioPanel = DevtoolsAudioPanel::default();
    let mut alife: DevtoolsAlifePanel = DevtoolsAlifePanel::default();
    let mut graphics: DevtoolsGraphicsPanel = DevtoolsGraphicsPanel::default();

    *audio.get_audio_mut() = create_audio();
    *alife.get_alife_mut() = create_alife();
    graphics.get_graphics_mut().set_strip(DevtoolsFrameStrip {
      times: vec![30.0, 32.0, 45.0, 31.0],
      median: 31.5,
      p99: 45.0,
      summary: String::from("142 frames over 5.0 s: median 34.7 ms, p99 56.0 ms, worst 57.3 ms (29 fps)"),
    });

    let context: egui::Context = egui::Context::default();

    // The same number of passes as the host's context.
    context.options_mut(|options| options.max_passes = DevtoolsPanels::PASSES);

    Self {
      context,
      windows: DevtoolsPanels::default(),
      graphics,
      alife,
      weather: DevtoolsWeatherPanel::default(),
      inspector: DevtoolsInspectorPanel::default(),
      audio,
      texts: Vec::new(),
      row: Vec::new(),
      faults: Vec::new(),
      built: 0,
      scale,
    }
  }

  fn find_text(&self, title: &str) -> egui::Rect {
    self
      .texts
      .iter()
      .find(|(text, _)| text == title)
      .map(|(_, rect)| *rect)
      .unwrap_or_else(|| panic!("'{title}' is painted"))
  }

  /// Drags the title in device pixels as the bridge's `drag` does, and returns its offset from the pointer's travel.
  fn drag_title(&mut self, open: &[DevtoolsPanelKind], kind: DevtoolsPanelKind, by: egui::Vec2) -> egui::Vec2 {
    let grabbed: egui::Pos2 = self.find_text(kind.get_title()).center();
    let travel: egui::Vec2 = by / self.scale;
    let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
      pos,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.build(open, vec![egui::Event::PointerMoved(grabbed)]);
    self.build(open, vec![button(grabbed, true)]);

    for step in 1..=DRAG_MOVES {
      let share: f32 = step as f32 / DRAG_MOVES as f32;

      self.build(open, vec![egui::Event::PointerMoved(grabbed + travel * share)]);
    }

    self.build(open, vec![button(grabbed + travel, false)]);
    self.hold(open, BUILDS);

    (self.find_text(kind.get_title()).center() - (grabbed + travel)) * self.scale
  }

  fn hold(&mut self, open: &[DevtoolsPanelKind], builds: usize) {
    for _ in 0..builds {
      self.build(open, Vec::new());
    }
  }

  fn click(&mut self, open: &[DevtoolsPanelKind], title: &str) {
    let at: egui::Pos2 = self
      .texts
      .iter()
      .find(|(text, _)| text == title)
      .map(|(_, rect)| rect.center())
      .unwrap_or_else(|| panic!("'{title}' is painted"));
    let press = |pressed: bool| egui::Event::PointerButton {
      pos: at,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.build(open, vec![egui::Event::PointerMoved(at), press(true)]);
    self.build(open, vec![press(false)]);
  }

  fn build(&mut self, open: &[DevtoolsPanelKind], events: Vec<egui::Event>) {
    let mut joining: Vec<DevtoolsPanelKind> = open.iter().copied().filter(|kind| !self.row.contains(kind)).collect();

    joining.sort();
    self.row.retain(|kind| open.contains(kind));
    self.row.extend(joining.iter().copied());

    let Self {
      context,
      windows,
      graphics,
      alife,
      weather,
      inspector,
      audio,
      ..
    } = self;
    let all: [&mut dyn DevtoolsPanel; 5] = [graphics, alife, weather, inspector, audio];
    let mut lent: Vec<&mut dyn DevtoolsPanel> = all
      .into_iter()
      .filter(|panel| open.contains(&panel.get_kind()))
      .collect();
    let mut input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      // At 30 frames a second, so egui's animations run as in the game.
      time: Some(self.built as f64 / 30.0),
      events,
      focused: true,
      ..egui::RawInput::default()
    };

    input.viewports.insert(
      egui::ViewportId::ROOT,
      egui::ViewportInfo {
        native_pixels_per_point: Some(self.scale),
        ..egui::ViewportInfo::default()
      },
    );

    let mut output: egui::FullOutput = context.run_ui(input, |ui| windows.show(ui.ctx(), FREE, &mut lent));

    output.textures_delta.clear();

    // Fills of the panels' windows, cut to their clips; egui paints nothing of a window it is still sizing.
    let fill: egui::Color32 = egui::Color32::from_black_alpha(220);
    let mut frames: Vec<egui::Rect> = Vec::new();

    self.texts.clear();

    for clipped in output.shapes {
      match clipped.shape {
        egui::Shape::Text(text) => self.texts.push((
          text.galley.text().to_owned(),
          text.galley.rect.translate(text.pos.to_vec2()),
        )),
        egui::Shape::Rect(rect) if rect.fill == fill => frames.push(rect.rect.intersect(clipped.clip_rect)),
        _ => {}
      }
    }

    // A shown window is found by the fill painted under its title.
    let shown: Vec<(DevtoolsPanelKind, egui::Rect)> = open
      .iter()
      .filter_map(|kind| {
        let title: egui::Pos2 = self
          .texts
          .iter()
          .find(|(text, _)| text == kind.get_title())
          .map(|(_, rect)| rect.center())?;

        frames
          .iter()
          .find(|frame| frame.contains(title))
          .map(|frame| (*kind, *frame))
      })
      .collect();
    let build: usize = self.built;

    self.built += 1;

    // egui sizes a new window unseen in its first build, and shows it in every later one.
    for kind in open.iter().filter(|kind| !joining.contains(kind)) {
      if !shown.iter().any(|(shown, _)| shown == kind) {
        self.faults.push(format!("build {build}: {kind:?} not shown"));
      }
    }

    for (index, (kind, rect)) in shown.iter().enumerate() {
      // The window is painted at the right edge that the row wrote into egui's record.
      let placed: Option<egui::Rect> = self
        .context
        .memory(|memory| memory.area_rect(self.windows.get_window_id(*kind)));

      if placed.is_some_and(|placed| (placed.right() - rect.right()).abs() > 1.0) {
        self.faults.push(format!(
          "build {build}: {kind:?} painted at {rect:?}, placed at {placed:?}"
        ));
      }

      for (other, over) in &shown[index + 1..] {
        if rect.shrink(0.5).intersects(*over) {
          self
            .faults
            .push(format!("build {build}: {kind:?} {rect:?} covers {other:?} {over:?}"));
        }
      }

      if rect.left() < FREE.left() - 0.5 {
        self
          .faults
          .push(format!("build {build}: {kind:?} {rect:?} out of the work area"));
      }
    }

    if let Some((kind, rect)) = shown.iter().find(|(kind, _)| *kind == self.row[0])
      && (rect.right() - (FREE.right() - 8.0)).abs() > 1.0
    {
      self
        .faults
        .push(format!("build {build}: {kind:?} {rect:?} first but off the right edge"));
    }
  }

  fn assert_clean(&self) {
    assert!(self.faults.is_empty(), "{:#?}", self.faults);
  }
}

#[test]
fn keeps_the_row_on_every_build_while_panels_open_one_after_another() {
  use DevtoolsPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

  // Opened with time to settle between, and one build apart, as fast as console lines come.
  for apart in [BUILDS, 1] {
    let mut opening: Opening = Opening::new();

    opening.hold(&[Audio], BUILDS);
    opening.hold(&[Audio, Graphics], BUILDS);
    opening.hold(&[Audio, Graphics, Alife], apart);
    opening.hold(&[Audio, Graphics, Alife, Weather], apart);
    opening.hold(&[Audio, Graphics, Alife, Weather, Inspector], BUILDS);
    opening.assert_clean();
  }
}

#[test]
fn keeps_the_row_on_every_build_while_panels_open_beside_ones_with_sections_opened() {
  use DevtoolsPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

  for apart in [BUILDS, 1] {
    let mut opening: Opening = Opening::new();

    opening.hold(&[Audio], BUILDS);
    opening.click(&[Audio], "Music and ambient");
    opening.hold(&[Audio, Graphics], BUILDS);
    opening.click(&[Audio, Graphics], "Memory");
    opening.hold(&[Audio, Graphics], BUILDS);
    opening.hold(&[Audio, Graphics, Alife], apart);
    opening.hold(&[Audio, Graphics, Alife, Weather], apart);
    opening.hold(&[Audio, Graphics, Alife, Weather, Inspector], BUILDS);
    opening.assert_clean();
  }
}

#[test]
fn keeps_the_row_on_every_build_while_panels_open_in_one_build() {
  use DevtoolsPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

  let mut opening: Opening = Opening::new();

  opening.hold(&[Audio, Graphics], BUILDS);
  opening.hold(&[Audio, Graphics, Alife, Weather, Inspector], BUILDS);
  opening.assert_clean();

  let mut opening: Opening = Opening::new();

  opening.hold(&[Audio, Graphics, Alife, Weather, Inspector], BUILDS);
  opening.assert_clean();
}

#[test]
fn keeps_the_row_on_every_build_while_a_panel_widens_as_its_first_read_comes() {
  use DevtoolsPanelKind::{Alife, Audio};

  // Alone and beside another panel, with tables that arrive a few builds after it opens, as the game's first read does.
  for open in [&[Alife][..], &[Audio, Alife][..]] {
    let mut opening: Opening = Opening::new();

    opening.alife = DevtoolsAlifePanel::default();
    opening.hold(open, 3);
    *opening.alife.get_alife_mut() = create_alife();
    opening.hold(open, BUILDS);
    opening.assert_clean();
  }
}

#[test]
fn stands_a_panel_dragged_far_by_its_title_under_where_the_pointer_let_it_go() {
  use DevtoolsPanelKind::{Audio, Graphics};

  // Over a thousand pixels, alone and left of another panel, at scales 1 and 1.5. egui's title drag rounds each build's
  // motion to whole pixels, so the title may drift by half a pixel a move. A panel drawn twice in one build would stand
  // a whole move ahead.
  let drift: f32 = DRAG_MOVES as f32 * 0.5;
  let mut offsets: Vec<String> = Vec::new();

  for scale in [1.0, SCALE] {
    for open in [&[Audio][..], &[Graphics, Audio][..]] {
      for by in [
        egui::vec2(-1148.0, 0.0),
        egui::vec2(-1148.0, 300.0),
        egui::vec2(-600.0, 40.0),
      ] {
        let mut opening: Opening = Opening::at_scale(scale);

        if open.len() > 1 {
          opening.hold(&open[..1], BUILDS);
        }

        opening.hold(open, BUILDS);

        let offset: egui::Vec2 = opening.drag_title(open, Audio, by);

        if offset.x.abs() > drift || offset.y.abs() > drift {
          offsets.push(format!("scale {scale}, {open:?}, by {by:?}: off by {offset:?}"));
        }
      }
    }
  }

  assert!(offsets.is_empty(), "{offsets:#?}");
}

#[test]
fn keeps_the_row_on_every_build_while_a_panel_shuts_and_opens_again() {
  use DevtoolsPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

  let mut opening: Opening = Opening::new();

  opening.hold(&[Audio, Graphics, Alife, Weather, Inspector], BUILDS);
  opening.hold(&[Audio, Graphics, Weather, Inspector], BUILDS);
  opening.hold(&[Audio, Graphics, Weather, Inspector, Alife], BUILDS);
  opening.assert_clean();
}
