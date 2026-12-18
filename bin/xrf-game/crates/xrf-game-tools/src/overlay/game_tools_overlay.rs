use std::cell::{Ref, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::{Arc, PoisonError};
use std::time::Instant;

use xrf_game_devtools::{DevtoolsBuild, DevtoolsPanelKind, DevtoolsProcessMemory, DevtoolsReadout};
use xrf_game_overlay::{OverlayContent, OverlayHold, OverlayHolds, OverlaySetup};
use xrf_game_platform::PlatformEvent;
use xrf_game_presentation::{
  GameConsoleShown, GameFrameTimesSummary, GameItemIcons, GameLayerContext, GameOverlayBuilt, GameOverlayLent,
  GameOverlayTools, GameRunning, GameViewTarget,
};
use xrf_logging::LogTail;

use crate::devtools::commands::game_tools_command::GameToolsCommand;
use crate::devtools::game_menu_bar::GameMenuBar;
use crate::devtools::game_menu_bar_context::GameMenuBarContext;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_sources::GamePanelSources;
use crate::devtools::game_readout_lines::GameReadoutLines;
use crate::draw::game_draw_context::GameDrawContext;
use crate::draw::game_drawing::GameDrawing;
use crate::game_tools_state::GameToolsState;
use crate::memory::game_process_memory::GameProcessMemory;
use crate::overlay::game_console_overlay::GameConsoleOverlay;
use crate::overlay::game_tools_content::GameToolsContent;
use crate::overlay::game_tools_taken::GameToolsTaken;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::timing::commands::game_timings_frame_command::GameTimingsFrameCommand;
use crate::timing::game_main_times_text::GameMainTimesText;
use crate::timing::game_tick_times::GameTickTimes;

/// The developer tools' half of the game's overlay in a development run, lent to it through its hooks: the console's
/// half (`GameConsoleOverlay`: the drawer, the tools' keys and Escape over them), then the readouts, the open panels,
/// the menu bar in tools mode and what the tools draw into the view. Tools mode is the open panels' (`GamePanels`),
/// read from the tools' state when asked; each build reads where the game stands once (`GamePresentationStatus`) and
/// shows every part from it, and times itself into play's `GameMainTimes`.
pub(crate) struct GameToolsOverlay {
  /// The tools' state, shared with their console, borrowed for one step at a time and never while a line runs.
  state: Rc<RefCell<GameToolsState>>,
  console: GameConsoleOverlay,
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
  /// Creates the tools' half over the tools' `state` with the drawer shut, showing `log`.
  pub(crate) fn new(log: Arc<LogTail>, state: Rc<RefCell<GameToolsState>>) -> Self {
    Self {
      console: GameConsoleOverlay::new(log, Rc::clone(&state)),
      state,
      sources: GamePanelSources::default(),
      menu_bar: GameMenuBar::default(),
      drawing: GameDrawing::default(),
      frame: Vec::new(),
      camera: Vec::new(),
      open: BTreeSet::new(),
      is_tools: false,
    }
  }

  /// Returns whether tools mode is on, as the open panels hold it.
  fn is_tools(&self) -> bool {
    self.state.borrow().panels.is_tools()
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
    lines.push(GameMainTimesText::create_readout_line(panel_context.main_times));

    lines
  }
}

/// The console's hooks are its half's (`GameConsoleOverlay`), with tools mode added; the build's add what the tools
/// show over it.
impl GameOverlayTools for GameToolsOverlay {
  fn get_setup(&self) -> OverlaySetup {
    self.console.get_setup()
  }

  fn hold(&self, holds: OverlayHolds) -> OverlayHolds {
    self.console.hold(OverlayHolds {
      is_tools: self.is_tools(),
      ..holds
    })
  }

  /// Takes the console and tools keys always; the tools key runs a `tools` line, so tools mode has one home. The
  /// screenshot and Pause keys are the player's, read by the game's overlay beside the quick keys.
  fn take_event(&mut self, event: &PlatformEvent, lent: GameOverlayLent<'_, '_>) -> bool {
    let GameOverlayLent { host, context } = lent;

    match self.console.take_key(event, host) {
      GameToolsTaken::Passed => false,
      GameToolsTaken::Kept => true,
      GameToolsTaken::ToolsAsked => {
        GameToolsCommand::run_switch_line(context, !self.is_tools());

        true
      }
    }
  }

  /// Asks tools mode off by the `tools` line, or closes the console's hold.
  fn close(&mut self, hold: OverlayHold, lent: GameOverlayLent<'_, '_>) {
    match hold {
      OverlayHold::Tools => GameToolsCommand::run_switch_line(lent.context, false),
      OverlayHold::Drawer | OverlayHold::Screen | OverlayHold::Menu => self.console.close(hold, lent),
    }
  }

  fn show_lines(&mut self, shown: Vec<GameConsoleShown>) -> bool {
    self.console.show_lines(shown)
  }

  /// Reads the process's memory at most once a second, then where the game stands, once: the readouts, the menu bar,
  /// the panels' simulation state and what the tools draw are all shown from it, as the status read and a capture's
  /// metadata render it. Each open panel is filled from what the build lends, never waiting; a click on the view the
  /// last build saw is lent once, to a panel that picks while open, else let go.
  fn prepare(&mut self, lent: GameOverlayLent<'_, '_>, item_icons: &GameItemIcons, now: Instant) {
    let GameOverlayLent { host, context } = lent;

    self.state.borrow_mut().memory.read_if_due(now, GameProcessMemory::read);

    let context: &GameLayerContext<'_> = context;
    let state: Ref<'_, GameToolsState> = self.state.borrow();
    let status: GamePresentationStatus = GamePresentationStatus::read(context, &state, now);
    let panel_context: GamePanelContext<'_> = GamePanelContext {
      click: host.take_view_click(),
      pace: status.get_sim_state().cloned(),
      item_icons: Some(item_icons),
      ..GamePanelContext::of(context, &state, now)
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
    self.is_tools = status.tools.is_on;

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
        ..self.console.lend_drawer()
      },
    }))
  }

  /// Closes the panels whose close buttons were clicked in the build, runs what the panels and the menu bar asked, then
  /// follows the build as the console's half does, and records the build's times.
  fn finish(&mut self, lent: GameOverlayLent<'_, '_>, built: GameOverlayBuilt) -> bool {
    let GameOverlayLent { host, context } = lent;

    let closed: Vec<DevtoolsPanelKind> = self.console.get_layer_mut().get_panels_mut().take_closed();

    self.state.borrow_mut().panels.close(closed);

    for ask in self.sources.take_asks().into_iter().chain(self.menu_bar.take_asks()) {
      ask.run(context);
    }

    let is_changed: bool = self.console.finish(
      GameOverlayLent {
        host: &mut *host,
        context: &mut *context,
      },
      built,
    );

    context
      .main_times
      .record_build(built.began, built.game_side, host.get_build_times());

    is_changed
  }
}
