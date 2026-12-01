use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use log::Level;
use xrf_error::XrfResult;
use xrf_game_console::{ConsoleChoice, ConsoleCompletion};
use xrf_game_developer::{
  DeveloperBuild, DeveloperEntry, DeveloperEntryKind, DeveloperFrame, DeveloperLayer, DeveloperPanelKind,
  DeveloperProcessMemory, DeveloperReadout, DeveloperSuggestion, DeveloperView,
};
use xrf_game_loop::{LoopFrame, LoopPace};
use xrf_game_platform::{PlatformEvent, PlatformSize, PlatformWindow};
use xrf_logging::{LogEntry, LogTail, LogTaken};

use crate::console::commands::game_pace_commands::GamePaceCommands;
use crate::console::commands::game_panel_commands::GamePanelCommands;
use crate::console::commands::game_screenshot_commands::GameScreenshotCommands;
use crate::console::flight::game_console_asker::GameConsoleAsker;
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::developer::game_bar::GameBar;
use crate::developer::game_bar_lent::GameBarLent;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_sources::GamePanelSources;
use crate::developer::game_readout_lines::GameReadoutLines;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_lent::GameDrawLent;
use crate::draw::game_drawing::GameDrawing;
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_input_fate::GameInputFate;
use crate::layer::game_layer::GameLayer;
use crate::layer::game_layer_context::GameLayerContext;
use crate::memory::game_process_memory::GameProcessMemory;
use crate::run::game_running::GameRunning;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::state::game_frame::GameFrame;
use crate::timing::game_tick_times::GameTickTimes;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;

/// The developer layer as the game runs it, over every other layer: tools mode's bar strip, the console's drawer, which
/// runs its lines through the game's console and shows the log's records, the toast of a tools' line while the drawer
/// is shut, the frame's readout with the loop's tick, pace and tick times, the main thread's times and the camera, the
/// panels held open, what the tools draw into the view (the outlined object, the actor's marker while the view is
/// elsewhere), the notice standing while the window's own input plays nothing, and the load's view while one runs.
/// While the drawer is open or tools mode is on (`GamePanels`) it has the keyboard and the mouse. It is built about 30
/// times a second, input or none, so a toast goes in its time; sooner once it took input. Each build is timed into the
/// context's `GameMainTimes`.
pub(crate) struct GameDeveloper {
  layer: DeveloperLayer,
  /// The log's records the console shows, taken as they come.
  log: Arc<LogTail>,
  /// When the layer was last sent, none before the first.
  sent: Option<Instant>,
  /// Whether the layer took input since it was last sent.
  is_changed: bool,
  /// What fills each panel while it is open, and owns its view.
  sources: GamePanelSources,
  /// What fills the bar while tools mode is on, and owns it.
  bar: GameBar,
  /// What the developer's tools draw into the view, sent from each build.
  drawing: GameDrawing,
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
      sources: GamePanelSources::default(),
      bar: GameBar::default(),
      drawing: GameDrawing::default(),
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
    let GameConsoleShown { text, answer, .. } = shown;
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

  /// The screenshot `event` asks in `context` by the running game's bindings, none for an event bound otherwise or
  /// while the drawer is open (`is_drawer_open`), whose line has the keyboard, as X-Ray's console swallows the key:
  /// one with the developer's tools while tools mode shows them, so a developer with panels open keeps them in the
  /// picture, else the world alone. Taken here, over every other layer, so it works in tools mode, while paused, while
  /// a free camera flies and during a replay.
  fn find_screenshot(
    event: &PlatformEvent,
    context: &GameLayerContext<'_>,
    is_drawer_open: bool,
  ) -> Option<GameScreenshotKind> {
    let press: GameBindingPress = context.flow.get_running()?.read_input(event)?;

    GameScreenshotKind::of_key(press, is_drawer_open, context.panels.is_tools())
  }

  /// What a change of whether the layer holds the keyboard and the mouse, from `was` to `is`, tells the chain.
  fn find_fate(was: bool, is: bool) -> GameInputFate {
    match (was, is) {
      (false, true) => GameInputFate::Seized,
      (true, false) => GameInputFate::Yielded,
      _ => GameInputFate::Kept,
    }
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

  /// The camera readout's lines at `now` in the `running` game (`GameReadoutLines`): the camera the view is drawn
  /// through, as `viewpoint` follows it; while a free camera flies, its speed and the actor's eyes under it.
  fn create_camera_lines(running: Option<&GameRunning>, viewpoint: &GameViewpoint, now: Instant) -> Vec<String> {
    let Some(running) = running else {
      return Vec::new();
    };

    GameReadoutLines::create_camera_lines(
      viewpoint.read_camera(running.get_loop().get_feed(), now),
      viewpoint.get_free_flight().as_ref(),
      running.get_latest().map(|frame| frame.state.camera.position),
    )
  }
}

impl GameLayer<GameLayerContext<'_>> for GameDeveloper {
  /// The screenshot key first, by the player's binding, while the drawer is shut (`find_screenshot`); then the console,
  /// tools and pause keys always, and keys, text and the mouse while the drawer is open or tools mode is on; opening
  /// the first of them seizes the keyboard and the mouse, shutting the last gives them back. The screenshot key takes
  /// its shot through the console's `screenshot`, the tools key and Escape set tools mode through `tools`, and the
  /// pause key switches the pause through `pause`, so each has one home.
  fn take_event(&mut self, event: &PlatformEvent, context: &mut GameLayerContext<'_>) -> GameInputFate {
    let was_holding: bool = self.layer.is_holding();

    if let Some(kind) = Self::find_screenshot(event, context, self.layer.is_open()) {
      context.run_console(&GameScreenshotCommands::create_line(kind), GameConsoleAsker::Screenshot);

      return GameInputFate::Kept;
    }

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

    if let Some(is_tools) = self.layer.take_tools_asked() {
      context.run_console(&GamePanelCommands::create_tools_line(is_tools), GameConsoleAsker::Key);
    }

    // As Escape's fallthrough, only where a game runs: there is nothing to pause before.
    if self.layer.take_pause_asked() && context.flow.get_running().is_some() {
      context.run_console(&GamePaceCommands::create_pause_line(None), GameConsoleAsker::Key);
    }

    self.layer.set_tools(context.panels.is_tools());

    Self::find_fate(was_holding, self.layer.is_holding())
  }

  /// Follows tools mode as a console line set it with no event, the drawer's or an agent's, seizing or giving back the
  /// keyboard and the mouse as it turns.
  fn settle_input(&mut self, context: &mut GameLayerContext<'_>) -> GameInputFate {
    let was_holding: bool = self.layer.is_holding();

    if self.layer.is_tools() == context.panels.is_tools() {
      return GameInputFate::Passed;
    }

    self.layer.set_tools(context.panels.is_tools());
    self.is_changed = true;

    match Self::find_fate(was_holding, self.layer.is_holding()) {
      GameInputFate::Kept => GameInputFate::Passed,
      fate => fate,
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
          .map(|ConsoleChoice { name, hint, line }| DeveloperSuggestion { text: name, hint, line })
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
    let shown: Vec<GameConsoleShown> = context.take_console_lines();

    // The last tools' line answered shows as a toast, which the layer keeps only while the drawer is shut.
    if let Some(toast) = shown.iter().rev().find_map(|shown| shown.create_toast(Instant::now())) {
      self.layer.toast(toast);
      self.is_changed = true;
    }

    self.push_entries(shown.into_iter().flat_map(Self::create_line_entries));
    self.push_entries(Self::create_log_entries(self.log.take()));

    let now: Instant = Instant::now();
    let period: Duration = self.get_period();

    if self.sent.is_some_and(|sent| now.duration_since(sent) < period) {
      return;
    }

    xrf_profiler::scope!("developer build");

    self.sent = Some(now);
    self.is_changed = false;

    // The process's memory, read at most once a second whatever the build's rate, for the readout and the panels.
    context.memory.read_if_due(now, GameProcessMemory::read);

    // Each panel the game holds open is filled from what the build lends, the view's latest frame report among it,
    // which the readout shows too. A click on the view the last build saw is lent once, to a panel that picks while
    // open, else let go.
    let open: &BTreeSet<DeveloperPanelKind> = context.panels.get_open();
    let lent: GamePanelLent<'_> = GamePanelLent {
      click: self.layer.take_view_click(),
      ..GamePanelLent::of(context, now)
    };
    let latest: Option<Arc<LoopFrame<GameFrame>>> = context.flow.get_running().and_then(GameRunning::get_latest);
    let pace: Option<LoopPace> = context.flow.get_running().map(GameRunning::get_pace);
    let mut lines: Vec<String> = DeveloperReadout::get_lines(
      lent.frame_report.as_deref(),
      lent
        .process_memory
        .map(DeveloperProcessMemory::from)
        .unwrap_or_default(),
    );

    let debug_view: GameDebugView = context.panels.get_debug_view();
    let viewpoint: &GameViewpoint = context.flow.get_viewpoint();

    lines.extend(GameReadoutLines::create_frame_lines(
      latest.as_deref(),
      pace.as_ref(),
      context
        .flow
        .get_running()
        .and_then(|running| running.get_weather().get_cycle()),
      debug_view,
    ));
    // What the loop's ticks cost, under the game's own lines, read from what the loop publishes beside its pace.
    lines.extend(
      lent
        .game_loop
        .map(|game_loop| GameTickTimes::read(game_loop).create_readout_line()),
    );
    // What the main thread's work costs, under the loop's, kept on this thread; shown while the level opens too.
    lines.push(lent.main_times.create_readout_line());

    let camera: Vec<String> = Self::create_camera_lines(context.flow.get_running(), viewpoint, now);

    // Each open panel filled, never waiting, and lent to the build; each shut one let go of.
    {
      xrf_profiler::scope!("developer panels");
      self.sources.fill(open, &lent);
    }

    // What the tools draw into the view, what the panels outline and the actor's marker among it, sent only as it
    // changes.
    self.drawing.update(
      context.view,
      &GameDrawLent {
        kinds: context.panels.get_drawn(),
        debug_view,
        outline: self.sources.find_outline(),
        game_loop: lent.game_loop,
        latest: latest.as_deref(),
        looks: context.flow.get_running().map(GameRunning::get_looks),
        is_actor_followed: viewpoint.get_followed() == GameFollowed::Actor,
        settings: context.settings.get(),
        now,
      },
    );

    // The bar is filled only while tools mode shows it.
    if self.layer.is_tools() {
      self.bar.fill(&GameBarLent {
        open,
        drawn: context.panels.get_drawn(),
        debug_view,
        pace: pace.as_ref(),
        followed: &viewpoint.get_followed(),
        is_window_input: context.window_input.is_playing(),
      });
    }

    let game_side: Duration = now.elapsed();
    let frame: DeveloperFrame = {
      xrf_profiler::scope!("developer layer build");

      self.layer.build(DeveloperBuild {
        view: Self::read_view(context.window),
        frame: &lines,
        camera: &camera,
        loading: context.flow.get_loading_view(),
        panels: self.sources.get_views_mut(open),
        bar: Some(self.bar.lend_bar()),
        notice: context.window_input.get_notice(),
      })
    };

    // A window's close button shut these in the build; what the panels and the bar asked in it runs after, its answers
    // shown in the drawer and toasted while it is shut.
    context.panels.close(self.layer.get_panels_mut().take_closed());

    for ask in self.sources.take_asks().into_iter().chain(self.bar.take_asks()) {
      ask.run(context);
    }

    context.view.draw_layer(frame);

    if let Some(text) = self.layer.take_copied() {
      context.window.get_clipboard_mut().write(&text);
    }

    context
      .main_times
      .record_build(now, game_side, self.layer.get_build_times());
  }

  /// When the layer is next built: now before its first, else a period after the last.
  fn get_due(&self) -> Option<Instant> {
    Some(self.sent.map_or_else(Instant::now, |sent| sent + self.get_period()))
  }
}
