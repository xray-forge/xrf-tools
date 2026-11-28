use std::sync::Arc;
use std::time::{Duration, Instant};

use log::Level;
use xrf_error::XrfResult;
use xrf_game_console::{ConsoleChoice, ConsoleCompletion};
use xrf_game_developer::{
  DeveloperEntry, DeveloperEntryKind, DeveloperFrame, DeveloperLayer, DeveloperPanelKind, DeveloperPanels,
  DeveloperReadout, DeveloperSuggestion, DeveloperView,
};
use xrf_game_loop::LoopFrame;
use xrf_game_movement::{MovementCamera, MovementHeading};
use xrf_game_platform::{PlatformEvent, PlatformSize, PlatformWindow};
use xrf_logging::{LogEntry, LogTail, LogTaken};
use xrf_math::glam::Vec3;
use xrf_renderer::RenderFrameReport;

use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::developer::game_alife_panel::GameAlifePanel;
use crate::developer::game_graphics_panel::GameGraphicsPanel;
use crate::layer::game_input_fate::GameInputFate;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::run::game_running::GameRunning;
use crate::state::game_frame::GameFrame;
use crate::time::game_clock::GameClock;

/// The developer layer as the game runs it, over every other layer: the console's drawer, which takes the keyboard and
/// the mouse while open and runs its lines through the game's console, the log's records shown in it, the frame's
/// readout with the loop's tick and the camera, the panels held open, and the load's view while one runs. It is built
/// about 30 times a second, sooner once it took input.
pub(crate) struct GameDeveloper {
  layer: DeveloperLayer,
  /// The log's records the console shows, taken as they come.
  log: Arc<LogTail>,
  /// When the layer was last sent, none before the first.
  sent: Option<Instant>,
  /// Whether the layer took input since it was last sent.
  is_changed: bool,
  /// The latest frame report the renderer sent, shown until the next by the readout and the graphics panel alike.
  frame_report: Option<Arc<RenderFrameReport>>,
  /// What fills the graphics panel while it is open.
  graphics: GameGraphicsPanel,
  /// What reads the running game for the A-Life panel while it is open.
  alife: GameAlifePanel,
}

impl GameDeveloper {
  /// How often the layer is built and sent: about 30 times a second, which its readouts need.
  const PERIOD: Duration = Duration::from_millis(33);

  /// The target the warning of records let go is shown under: the tail that let them go.
  const DROPPED_TARGET: &'static str = "xrf_logging";

  /// How soon it is built again once it took input: about a frame at 120 Hz, so the console answers a key at once and
  /// the mouse moving over it cannot build it at every event.
  const INPUT_PERIOD: Duration = Duration::from_millis(8);

  /// The layer with its console closed, showing `log`'s records.
  pub(crate) fn new(log: Arc<LogTail>) -> Self {
    Self {
      layer: DeveloperLayer::default(),
      log,
      sent: None,
      is_changed: false,
      frame_report: None,
      graphics: GameGraphicsPanel::default(),
      alife: GameAlifePanel::default(),
    }
  }

  /// Lists `suggestions` under the console's field.
  fn suggest(&mut self, suggestions: Vec<DeveloperSuggestion>) {
    self.layer.get_console_mut().suggest(suggestions);
    self.is_changed = true;
  }

  /// Replaces the line being typed with `line`, as completed.
  fn complete(&mut self, line: String) {
    self.layer.get_console_mut().complete(line);
    self.is_changed = true;
  }

  /// Adds `entries` at the bottom of the console, shown at the next build.
  fn push_entries(&mut self, entries: impl IntoIterator<Item = DeveloperEntry>) {
    let console = self.layer.get_console_mut();

    for entry in entries {
      console.push(entry);
      self.is_changed = true;
    }
  }

  /// A console line answered as the drawer shows it: the line echoed, then each of its answer's lines, failed or not.
  fn create_line_entries(shown: GameConsoleShown) -> impl Iterator<Item = DeveloperEntry> {
    let GameConsoleShown { text, answer } = shown;
    let kind: DeveloperEntryKind = if answer.is_failed {
      DeveloperEntryKind::Failure
    } else {
      DeveloperEntryKind::Answer
    };

    std::iter::once(DeveloperEntry {
      kind: DeveloperEntryKind::Echo,
      text,
    })
    .chain(answer.lines.into_iter().map(move |text| DeveloperEntry {
      kind: kind.clone(),
      text,
    }))
  }

  /// The log's records taken as the drawer shows them, after one warning of how many were let go, where any were.
  fn create_log_entries(taken: LogTaken) -> impl Iterator<Item = DeveloperEntry> {
    let LogTaken { entries, dropped } = taken;
    let dropped: Option<DeveloperEntry> = (dropped > 0).then(|| DeveloperEntry {
      kind: DeveloperEntryKind::Log {
        level: Level::Warn,
        target: String::from(Self::DROPPED_TARGET),
      },
      text: format!(
        "{dropped} log records came faster than the console takes them and were let go; the log file holds every one"
      ),
    });

    dropped.into_iter().chain(
      entries
        .into_iter()
        .map(|LogEntry { level, target, message }| DeveloperEntry {
          kind: DeveloperEntryKind::Log { level, target },
          text: message,
        }),
    )
  }

  /// How long after the layer was sent it is built again.
  fn get_period(&self) -> Duration {
    if self.is_changed {
      Self::INPUT_PERIOD
    } else {
      Self::PERIOD
    }
  }

  /// `window` as the layer draws over it now.
  fn read_view(window: &PlatformWindow) -> DeveloperView {
    let PlatformSize { width, height } = window.get_size();

    DeveloperView {
      width,
      height,
      scale: window.get_scale(),
      pixel_density: window.get_pixel_density(),
    }
  }

  /// Has the layer show the panels the game holds open, each filled only while open and never waiting: the graphics
  /// panel from the view's recent frame times, the latest frame report and the settings store; the A-Life panel from
  /// its read of the running game's loop, asked and polled.
  fn show_panels(&mut self, context: &GameLayerContext<'_>) {
    let panels: &mut DeveloperPanels = self.layer.get_panels_mut();

    panels.set_open(context.panels.get_open().clone());

    if panels.is_open(DeveloperPanelKind::Graphics) {
      self.graphics.fill(
        panels.get_graphics_mut().get_graphics_mut(),
        &context.settings,
        context.view.get_frame_times(),
        self.frame_report.as_ref(),
      );
    }

    if panels.is_open(DeveloperPanelKind::Alife) {
      self.alife.fill(
        panels.get_alife_mut().get_alife_mut(),
        context.flow.get_running().map(GameRunning::get_loop),
        Instant::now(),
      );
    } else {
      self.alife.shut();
    }
  }

  /// Runs what the panels asked of the settings in the build as console lines the drawer entered, so each answer or
  /// refusal shows in the drawer, open while a panel is clicked.
  fn run_panel_asks(&mut self, context: &mut GameLayerContext<'_>) {
    let lines: Vec<String> =
      GameGraphicsPanel::take_lines(self.layer.get_panels_mut().get_graphics_mut().get_graphics_mut());

    for line in lines {
      context.run_console(&line, GameConsoleAsker::Drawer);
    }
  }

  /// Where `camera` stands and which way it faces, as xrf-app's camera readout writes them: the engine's axes, then the
  /// heading and pitch in degrees.
  fn get_camera_lines(camera: MovementCamera) -> Vec<String> {
    let position: Vec3 = camera.position;
    let heading: MovementHeading = camera.get_heading();

    vec![
      format!("x {:.1} y {:.1} z {:.1}", position.x, position.y, position.z),
      format!(
        "h {:.1}° p {:.1}°",
        heading.yaw.to_degrees(),
        heading.pitch.to_degrees()
      ),
    ]
  }
}

impl GameLayer<GameLayerContext<'_>> for GameDeveloper {
  /// The console key always, and keys, text and the mouse while the console is open; opening it seizes the keyboard and
  /// the mouse, closing it gives them back.
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputFate {
    let was_open: bool = self.layer.is_open();

    if !self.layer.take(event, Self::read_view(context.window)) {
      return GameInputFate::Passed;
    }

    self.is_changed = true;

    // The clipboard is read only for a paste, here on the main thread, as SDL keeps it.
    if self.layer.take_paste_asked()
      && let Some(text) = context.window.get_clipboard_mut().read()
    {
      self.layer.paste(text);
    }

    match (was_open, self.layer.is_open()) {
      (false, true) => GameInputFate::Seized,
      (true, false) => GameInputFate::Yielded,
      _ => GameInputFate::Kept,
    }
  }

  /// Runs the lines entered into the drawer, completes the line Tab asked to and suggests what the line typed may
  /// become, and takes the load's picture as it arrives.
  fn update(&mut self, context: &mut GameLayerContext<'_>) -> XrfResult<()> {
    // The drawer shows each line's answer as the context readies it, in the order entered.
    for line in self.layer.get_console_mut().take_entered() {
      context.run_console(&line, GameConsoleAsker::Drawer);
    }

    if let Some(line) = self.layer.get_console_mut().take_completing() {
      self.complete(context.complete_console(&line).line);
    }

    // After a completion, so the line it left is suggested from at once.
    if let Some(line) = self.layer.get_console_mut().take_typed() {
      let ConsoleCompletion { choices, .. } = context.complete_console(&line);

      self.suggest(
        choices
          .into_iter()
          .map(|ConsoleChoice { name, hint }| DeveloperSuggestion { text: name, hint })
          .collect(),
      );
    }

    if let Some(picture) = context.flow.take_loading_picture() {
      self.layer.set_loading_picture(&picture);
    }

    Ok(())
  }

  /// Shows the lines run through the console, whichever layer entered them, and the log's records since, then builds
  /// the layer and has the view draw it, when its period has passed or sooner once it took input: the frame's readout
  /// with the loop's tick in the top left, the camera in the bottom right, or the load's view over the whole window
  /// while the level loads.
  fn draw(&mut self, context: &mut GameLayerContext<'_>) {
    // The tail keeps info and up whatever the filter shows, so a filter raised and lowered again loses nothing, and
    // debug records only while the filter is lowered to them.
    self
      .log
      .set_level(self.layer.get_console_mut().get_log().get_filter().get_kept_level());
    self.push_entries(
      context
        .take_console_lines()
        .into_iter()
        .flat_map(Self::create_line_entries),
    );
    self.push_entries(Self::create_log_entries(self.log.take()));

    let now: Instant = Instant::now();
    let period: Duration = self.get_period();

    if self.sent.is_some_and(|sent| now.duration_since(sent) < period) {
      return;
    }

    self.sent = Some(now);
    self.is_changed = false;

    if let Some(report) = context.view.take_frame_report() {
      self.frame_report = Some(Arc::from(report));
    }

    let latest: Option<Arc<LoopFrame<GameFrame>>> = context.flow.get_running().and_then(GameRunning::get_latest);
    let mut lines: Vec<String> = DeveloperReadout::get_lines(self.frame_report.as_deref());

    lines.push(
      latest
        .as_deref()
        .map_or_else(|| String::from("Starting"), |frame| format!("Tick {}", frame.tick)),
    );

    // The day the latest tick stands at and the cycle presentation asked, as `09:00 · w_clear1`.
    if let Some(frame) = latest.as_deref() {
      let cycle: &str = context
        .flow
        .get_running()
        .and_then(|running| running.get_weather().get_cycle())
        .unwrap_or("no weather");

      lines.push(format!(
        "{} · {cycle}",
        GameClock::format_time_of_day(frame.state.time_of_day)
      ));
    }

    let camera: Vec<String> = latest
      .as_deref()
      .map_or_else(Vec::new, |frame| Self::get_camera_lines(frame.state.camera));

    self.show_panels(context);

    let frame: DeveloperFrame = self.layer.build(
      Self::read_view(context.window),
      &lines,
      &camera,
      context.flow.get_loading_view(),
    );

    // A window's close button shut these in the build.
    context.panels.close(self.layer.get_panels_mut().take_closed());
    self.run_panel_asks(context);
    context.view.draw_layer(frame);

    if let Some(text) = self.layer.take_copied() {
      context.window.get_clipboard_mut().write(&text);
    }
  }

  /// When the layer is next built: now before its first, else a period after the last.
  fn get_due(&self) -> Option<Instant> {
    Some(self.sent.map_or_else(Instant::now, |sent| sent + self.get_period()))
  }
}
