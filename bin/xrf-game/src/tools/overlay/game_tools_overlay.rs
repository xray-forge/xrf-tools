use std::collections::BTreeSet;
use std::sync::{Arc, PoisonError};
use std::time::Instant;

use xrf_game_command::CommandDeclaration;
use xrf_game_devtools::{DevtoolsBuild, DevtoolsPanelKind, DevtoolsProcessMemory, DevtoolsReadout};
use xrf_game_overlay::{OverlayContent, OverlayHold, OverlayHolds, OverlaySetup};
use xrf_game_platform::PlatformEvent;
use xrf_logging::LogTail;

use crate::catalog::game_item_icons::GameItemIcons;
use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
use crate::console::flight::game_console_shown::GameConsoleShown;
use crate::console::flight::game_console_source::GameConsoleSource;
use crate::input::game_binding_press::GameBindingPress;
use crate::layer::game_extensions::GameExtensions;
use crate::layer::game_layer_context::GameLayerContext;
use crate::overlay::game_overlay_built::GameOverlayBuilt;
use crate::overlay::game_overlay_lent::GameOverlayLent;
use crate::overlay::game_overlay_tools::GameOverlayTools;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::run::game_running::GameRunning;
use crate::tools::devtools::commands::game_tools_command::GameToolsCommand;
use crate::tools::devtools::game_menu_bar::GameMenuBar;
use crate::tools::devtools::game_menu_bar_context::GameMenuBarContext;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panel_sources::GamePanelSources;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::devtools::game_readout_lines::GameReadoutLines;
use crate::tools::draw::game_draw_context::GameDrawContext;
use crate::tools::draw::game_drawing::GameDrawing;
use crate::tools::memory::game_memory_watch::GameMemoryWatch;
use crate::tools::memory::game_process_memory::GameProcessMemory;
use crate::tools::overlay::game_tools_content::GameToolsContent;
use crate::tools::overlay::game_tools_drawer::GameToolsDrawer;
use crate::tools::overlay::game_tools_taken::GameToolsTaken;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::screenshot::game_screenshot_command::GameScreenshotCommand;
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tools::timing::commands::game_timings_frame_command::GameTimingsFrameCommand;
use crate::tools::timing::game_main_times::GameMainTimes;
use crate::tools::timing::game_tick_times::GameTickTimes;
use crate::view::game_view_target::GameViewTarget;

/// The developer tools' half of the game's overlay, lent to it through its hooks: the console drawer and the tools'
/// keys (`GameToolsDrawer`), the screenshot key, the readouts, the open panels, the menu bar in tools mode and what the
/// tools draw into the view. Tools mode is the open panels' (`GamePanels`), read from the extensions when asked; each
/// build reads where the game stands once (`GamePresentationStatus`) and shows every part from it, and times itself
/// into `GameMainTimes`.
pub(crate) struct GameToolsOverlay {
  drawer: GameToolsDrawer,
  /// Log records the drawer shows.
  log: Arc<LogTail>,
  /// Panel sources, owning their views.
  sources: GamePanelSources,
  /// Menu bar source, owning the menu bar.
  menu_bar: GameMenuBar,
  /// Tool drawings, sent from each build.
  drawing: GameDrawing,
  /// Frame readout lines, top left, as the last build prepared them.
  frame: Vec<String>,
  /// Camera readout lines, bottom right, as the last build prepared them.
  camera: Vec<String>,
  /// Panels the game held open at the last build.
  open: BTreeSet<DevtoolsPanelKind>,
  /// Whether tools mode was on at the last build, which shows the menu bar.
  is_tools: bool,
}

impl GameToolsOverlay {
  /// Creates the tools' half with the drawer shut, showing `log`.
  pub(crate) fn new(log: Arc<LogTail>) -> Self {
    Self {
      drawer: GameToolsDrawer::default(),
      log,
      sources: GamePanelSources::default(),
      menu_bar: GameMenuBar::default(),
      drawing: GameDrawing::default(),
      frame: Vec::new(),
      camera: Vec::new(),
      open: BTreeSet::new(),
      is_tools: false,
    }
  }

  /// Returns whether tools mode is on, as the open panels among `extensions` hold it.
  fn is_tools(extensions: &GameExtensions) -> bool {
    extensions.get::<GamePanels>().is_some_and(GamePanels::is_tools)
  }

  /// Runs the `tools` line turning tools mode on where `is_tools`, else off, as a key's.
  fn run_tools_line(context: &mut GameLayerContext<'_>, is_tools: bool) {
    match GameToolsCommand::create_switch_line(is_tools) {
      Ok(line) => {
        context.run_console(&line, GameConsoleSource::Key);
      }
      Err(refusal) => log::error!("The tools key's line is refused: {refusal}"),
    }
  }

  /// Returns the screenshot `event` asks for by the game's bindings, or `None` when bound otherwise or the drawer is
  /// open, as in X-Ray. Tools mode takes a shot with tools, else a clean one; read before every layer, so it works in
  /// tools mode, paused, flying and replaying.
  fn find_screenshot(&self, event: &PlatformEvent, context: &GameLayerContext<'_>) -> Option<GameScreenshotKind> {
    let press: GameBindingPress = context.flow.get_running()?.read_input(event)?;

    GameScreenshotKind::of_key(press, self.drawer.is_open(), Self::is_tools(&context.extensions))
  }

  /// Mirrors the drawer into the open panels among `extensions`, for whoever reads where the game stands.
  fn mirror_drawer(&self, extensions: &mut GameExtensions) {
    if let Some(panels) = extensions.get_mut::<GamePanels>() {
      panels.set_drawer_open(self.drawer.is_open());
    }
  }

  /// Creates the frame readout's lines: the view's latest frame report, the 1% low over the span the `timings frame`
  /// line reads, so the two agree, and process memory; then the game's lines from `status`, what the loop's ticks cost
  /// and what the main thread's work costs, shown while the level opens too.
  fn create_frame_lines(status: &GamePresentationStatus, panel_context: &GamePanelContext<'_>) -> Vec<String> {
    // Copied under the render thread's lock and sorted after it is let go.
    let times: Vec<f32> = panel_context
      .frame_times
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .read(GameTimingsFrameCommand::SPAN);
    let mut lines: Vec<String> = DevtoolsReadout::get_lines(
      panel_context.frame_report.as_deref(),
      GameFrameTimesSummary::of(times).map(|summary| summary.p99),
      panel_context
        .process_memory
        .map(DevtoolsProcessMemory::from)
        .unwrap_or_default(),
    );

    lines.extend(GameReadoutLines::create_frame_lines(status));
    lines.extend(
      panel_context
        .game_loop
        .map(|game_loop| GameTickTimes::read(game_loop).create_readout_line()),
    );
    lines.extend(panel_context.main_times.map(GameMainTimes::create_readout_line));

    lines
  }
}

impl GameOverlayTools for GameToolsOverlay {
  fn get_setup(&self) -> OverlaySetup {
    GameToolsDrawer::SETUP
  }

  fn hold(&self, holds: OverlayHolds, extensions: &GameExtensions) -> OverlayHolds {
    self.drawer.hold(OverlayHolds {
      is_tools: Self::is_tools(extensions),
      ..holds
    })
  }

  /// Takes the screenshot key while the drawer is shut and the console, tools and pause keys always. The screenshot,
  /// tools and pause keys run `screenshot`, `tools` and `pause` lines, so each has one home; the pause only where a game
  /// runs, as there is nothing to pause before.
  fn take_event(&mut self, event: &PlatformEvent, lent: GameOverlayLent<'_, '_>) -> bool {
    let GameOverlayLent { host, context } = lent;

    if let Some(kind) = self.find_screenshot(event, context) {
      match GameScreenshotCommand::create_kind_line(kind) {
        Ok(line) => {
          context.run_console(&line, GameConsoleSource::Screenshot);
        }
        Err(refusal) => log::error!("The screenshot key's line is refused: {refusal}"),
      }

      return true;
    }

    match self.drawer.take_key(event, host) {
      GameToolsTaken::Passed => return false,
      GameToolsTaken::Kept => {}
      GameToolsTaken::ToolsAsked => Self::run_tools_line(context, !Self::is_tools(&context.extensions)),
      GameToolsTaken::PauseAsked if context.flow.get_running().is_some() => {
        match GamePauseCommand::create_line(&GamePauseArguments { switch: None }) {
          Ok(line) => {
            context.run_console(&line, GameConsoleSource::Key);
          }
          Err(refusal) => log::error!("The Pause key's line is refused: {refusal}"),
        }
      }
      GameToolsTaken::PauseAsked => {}
    }

    self.mirror_drawer(&mut context.extensions);

    true
  }

  /// Shuts the drawer, or asks tools mode off by the `tools` line.
  fn close(&mut self, hold: OverlayHold, lent: GameOverlayLent<'_, '_>) {
    let GameOverlayLent { host, context } = lent;

    match hold {
      OverlayHold::Drawer => {
        self.drawer.set_open(false, host);
        self.mirror_drawer(&mut context.extensions);
      }
      OverlayHold::Tools => Self::run_tools_line(context, false),
      OverlayHold::Screen | OverlayHold::Menu => {}
    }
  }

  fn show_lines(&mut self, shown: Vec<GameConsoleShown>) -> bool {
    self.drawer.show(shown, &self.log)
  }

  /// Reads the process's memory at most once a second, then where the game stands, once: the readouts, the menu bar,
  /// the panels' simulation state and what the tools draw are all shown from it, as the status read and a capture's
  /// metadata render it. Each open panel is filled from what the build lends, never waiting; a click on the view the
  /// last build saw is lent once, to a panel that picks while open, else let go.
  fn prepare(&mut self, lent: GameOverlayLent<'_, '_>, item_icons: &GameItemIcons, now: Instant) {
    let GameOverlayLent { host, context } = lent;

    if let Some(memory) = context.extensions.get_mut::<GameMemoryWatch>() {
      memory.read_if_due(now, GameProcessMemory::read);
    }

    let context: &GameLayerContext<'_> = context;
    let status: GamePresentationStatus = GamePresentationStatus::read(context, now);
    let panel_context: GamePanelContext<'_> = GamePanelContext {
      click: host.take_view_click(),
      pace: status.get_sim_state().cloned(),
      item_icons: Some(item_icons),
      ..GamePanelContext::of(context, now)
    };

    self.frame = Self::create_frame_lines(&status, &panel_context);
    self.camera = GameReadoutLines::create_camera_lines(&status);

    {
      xrf_profiler::scope!("devtools panels");
      self.sources.fill(&status.tools.panels, &panel_context);
    }

    // What the tools draw into the view, what the panels outline and the actor's marker among it, sent only as it
    // changes.
    self.drawing.update(
      context.view,
      &GameDrawContext {
        kinds: &status.view.drawn,
        debug_view: status.view.debug_view,
        outline: self.sources.find_outline(),
        game_loop: panel_context.game_loop,
        latest: status.get_latest(),
        object_visuals: context.flow.get_running().map(GameRunning::get_object_visuals),
        is_actor_view_target: status.view.view_target == GameViewTarget::Actor,
        settings: context.settings.get(),
        now,
      },
    );

    // The menu bar is filled only while tools mode shows it.
    self.is_tools = Self::is_tools(&context.extensions);

    if self.is_tools {
      self.menu_bar.fill(&GameMenuBarContext {
        open: &status.tools.panels,
        drawn: &status.view.drawn,
        debug_view: status.view.debug_view,
        pace: status.get_sim_state(),
        view_target: &status.view.view_target,
        is_window_input: status.is_window_input,
      });
    }

    self.open = status.tools.panels;
  }

  /// Lends the drawer, the readouts, the open panels and, in tools mode, the menu bar.
  fn lend(&mut self) -> Option<Box<dyn OverlayContent + '_>> {
    Some(Box::new(GameToolsContent {
      devtools: DevtoolsBuild {
        frame: &self.frame,
        camera: &self.camera,
        panels: self.sources.get_views_mut(&self.open),
        menu_bar: Some(self.menu_bar.lend_menu_bar()),
        is_tools: self.is_tools,
        ..self.drawer.lend()
      },
    }))
  }

  /// Closes the panels whose close buttons were clicked in the build, runs what the panels and the menu bar asked and
  /// the lines entered into the drawer, copies the drawer's shown rows for a copy with nothing selected, and records
  /// the build's times.
  fn finish(&mut self, lent: GameOverlayLent<'_, '_>, built: GameOverlayBuilt) -> bool {
    let GameOverlayLent { host, context } = lent;

    if let Some(panels) = context.extensions.get_mut::<GamePanels>() {
      panels.close(self.drawer.get_layer_mut().get_panels_mut().take_closed());
    }

    for ask in self.sources.take_asks().into_iter().chain(self.menu_bar.take_asks()) {
      ask.run(context);
    }

    let is_changed: bool = self.drawer.take_lines(context);

    if built.is_copy_unselected
      && let Some(text) = self.drawer.format_shown()
    {
      context.window.get_clipboard_mut().write(&text);
    }

    if let Some(main_times) = context.extensions.get_mut::<GameMainTimes>() {
      main_times.record_build(built.began, built.game_side, host.get_build_times());
    }

    is_changed
  }
}
