use crate::panel::alife::developer_alife_panel::DeveloperAlifePanel;
use crate::panel::audio::developer_audio_panel::DeveloperAudioPanel;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_panels::DeveloperPanels;
use crate::panel::graphics::developer_frame_strip::DeveloperFrameStrip;
use crate::panel::graphics::developer_graphics_panel::DeveloperGraphicsPanel;
use crate::panel::inspector::developer_inspector_panel::DeveloperInspectorPanel;
use crate::panel::weather::developer_weather_panel::DeveloperWeatherPanel;
use crate::tests::developer_panel_width::{FREE, SCREEN, create_alife, create_audio};

/// How many builds each step of a test holds its panels open, past the few egui takes to lay a new window out.
const BUILDS: usize = 6;

/// Points to pixels, as a 4K window at 150 %.
const SCALE: f32 = 1.5;

/// How many moves the bridge's `drag` plays: its 300 ms, a move each 25 ms.
const DRAG_MOVES: usize = 12;

/// The five real panels, the audio and A-Life ones filled as on Zaton, and the layer's panel windows over a context of
/// their own in a 4K room.
struct Opening {
  context: egui::Context,
  windows: DeveloperPanels,
  graphics: DeveloperGraphicsPanel,
  alife: DeveloperAlifePanel,
  weather: DeveloperWeatherPanel,
  inspector: DeveloperInspectorPanel,
  audio: DeveloperAudioPanel,
  /// The texts the last build painted and where.
  texts: Vec<(String, egui::Rect)>,
  /// The open panels in the row's order: as they were opened, those opened in one build in their kinds' order.
  row: Vec<DeveloperPanelKind>,
  /// What went wrong on each build, with the build's number.
  faults: Vec<String>,
  built: usize,
  /// Device pixels per point.
  scale: f32,
}

impl Opening {
  fn new() -> Self {
    Self::at_scale(SCALE)
  }

  /// As `new`, drawn at `scale` device pixels a point.
  fn at_scale(scale: f32) -> Self {
    let mut audio: DeveloperAudioPanel = DeveloperAudioPanel::default();
    let mut alife: DeveloperAlifePanel = DeveloperAlifePanel::default();
    let mut graphics: DeveloperGraphicsPanel = DeveloperGraphicsPanel::default();

    *audio.get_audio_mut() = create_audio();
    *alife.get_alife_mut() = create_alife();
    graphics.get_graphics_mut().set_strip(DeveloperFrameStrip {
      times: vec![30.0, 32.0, 45.0, 31.0],
      median: 31.5,
      p99: 45.0,
      summary: String::from("142 frames over 5.0 s: median 34.7 ms, p99 56.0 ms, worst 57.3 ms (29 fps)"),
    });

    let context: egui::Context = egui::Context::default();

    // As the layer's context lets them.
    context.options_mut(|options| options.max_passes = DeveloperPanels::PASSES);

    Self {
      context,
      windows: DeveloperPanels::default(),
      graphics,
      alife,
      weather: DeveloperWeatherPanel::default(),
      inspector: DeveloperInspectorPanel::default(),
      audio,
      texts: Vec::new(),
      row: Vec::new(),
      faults: Vec::new(),
      built: 0,
      scale,
    }
  }

  /// Where the last build painted the text `title`.
  fn find_text(&self, title: &str) -> egui::Rect {
    self
      .texts
      .iter()
      .find(|(text, _)| text == title)
      .map(|(_, rect)| *rect)
      .unwrap_or_else(|| panic!("'{title}' is painted"))
  }

  /// Drags `kind`'s window by its title `by` device pixels as the bridge's `drag` plays it, `open` lent throughout:
  /// the pointer placed, pressed a build later, its moves a build apart, released a build after the last; then holds
  /// it a few builds. Answers how far the title stands from where the pointer's travel puts it, in device pixels.
  fn drag_title(&mut self, open: &[DeveloperPanelKind], kind: DeveloperPanelKind, by: egui::Vec2) -> egui::Vec2 {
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

  /// Builds `builds` frames with `open` lent, checking the row after each.
  fn hold(&mut self, open: &[DeveloperPanelKind], builds: usize) {
    for _ in 0..builds {
      self.build(open, Vec::new());
    }
  }

  /// Clicks the text `title` the last build painted, over the two builds a click takes, `open` lent throughout.
  fn click(&mut self, open: &[DeveloperPanelKind], title: &str) {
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

  /// Builds one frame with `open` lent and `events` given, and notes where the windows it shows break the row: one
  /// covering another, or the first in the row not at the room's right edge.
  fn build(&mut self, open: &[DeveloperPanelKind], events: Vec<egui::Event>) {
    let mut joining: Vec<DeveloperPanelKind> = open.iter().copied().filter(|kind| !self.row.contains(kind)).collect();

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
    let all: [&mut dyn DeveloperPanel; 5] = [graphics, alife, weather, inspector, audio];
    let mut lent: Vec<&mut dyn DeveloperPanel> = all
      .into_iter()
      .filter(|panel| open.contains(&panel.get_kind()))
      .collect();
    let mut input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      // A 30-frame-a-second game, so egui's animations run as they do in it.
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

    // The panels' window fills, where each window was painted, as far as its clip lets it show; egui paints nothing of
    // a window it is still sizing.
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

    // Each shown window by the fill painted under its title.
    let shown: Vec<(DeveloperPanelKind, egui::Rect)> = open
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

    // egui sizes a new window unseen in the build it opens; after that each is shown every build.
    for kind in open.iter().filter(|kind| !joining.contains(kind)) {
      if !shown.iter().any(|(shown, _)| shown == kind) {
        self.faults.push(format!("build {build}: {kind:?} not shown"));
      }
    }

    for (index, (kind, rect)) in shown.iter().enumerate() {
      // Painted standing by the right edge egui's record of the window gives it, where the row put it.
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
          .push(format!("build {build}: {kind:?} {rect:?} out of the room"));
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
  use DeveloperPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

  // Settled between each, and a build apart, as fast as console lines come.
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
  use DeveloperPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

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
  use DeveloperPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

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
  use DeveloperPanelKind::{Alife, Audio};

  // Alone, and beside another, its tables coming a few builds after it opens, as the game's first read does.
  for open in [&[Alife][..], &[Audio, Alife][..]] {
    let mut opening: Opening = Opening::new();

    opening.alife = DeveloperAlifePanel::default();
    opening.hold(open, 3);
    *opening.alife.get_alife_mut() = create_alife();
    opening.hold(open, BUILDS);
    opening.assert_clean();
  }
}

#[test]
fn stands_a_panel_dragged_far_by_its_title_under_where_the_pointer_let_it_go() {
  use DeveloperPanelKind::{Audio, Graphics};

  // Alone and left of another, as the bridge drags over a thousand pixels, at a scale of one and at 4K's 150 %.
  // egui's title drag adds each build's motion to a place it rounds to whole pixels, so the title may drift by up to
  // half a pixel a move; a panel drawn twice in the build it leaves the row stood a whole move ahead.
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
  use DeveloperPanelKind::{Alife, Audio, Graphics, Inspector, Weather};

  let mut opening: Opening = Opening::new();

  opening.hold(&[Audio, Graphics, Alife, Weather, Inspector], BUILDS);
  opening.hold(&[Audio, Graphics, Weather, Inspector], BUILDS);
  opening.hold(&[Audio, Graphics, Weather, Inspector, Alife], BUILDS);
  opening.assert_clean();
}
