//! Fixtures of the tools' tests, which also re-export this crate's, presentation's and the server's.

use std::cell::{Ref, RefMut};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;
use xrf_collections::BTreeSet;
use xrf_error::XrfResult;
use xrf_game_devtools::DevtoolsBuild;
use xrf_game_loop::LoopPace;
use xrf_game_overlay::{
  OverlayBuild, OverlayCopy, OverlayFrame, OverlayHold, OverlayHolds, OverlayHost, OverlayTaken, OverlayView,
};
use xrf_game_platform::PlatformEvent;
use xrf_game_presentation::fixtures::fixture_console::UNTIMED;
pub(crate) use xrf_game_presentation::fixtures::fixture_console::{lend_play, list_screen_lines, run_line};
pub(crate) use xrf_game_presentation::fixtures::fixture_played::GameScreenshotAskedFixture;
use xrf_game_presentation::fixtures::fixture_played::{GamePlayedAssembly, GamePlayedFixture};
pub(crate) use xrf_game_presentation::fixtures::fixture_presentation::{
  StubView, micros, names, screenshot_frame, silent_audio, temporary_directory,
};
use xrf_game_presentation::fixtures::fixture_run::create_run_info;
use xrf_game_presentation::{
  GameConsole, GameFrameTimes, GameHitchCounts, GameLevelStreamingState, GameOverlayContent, GameRunContext,
  GameScreenshotAnswer, GameScreenshotKind, GameScreenshotPlace, GameSoundRead, GameStreamedLevel, GameViewTarget,
};
use xrf_game_server::GameFlowStage;
pub(crate) use xrf_game_server::fixtures::fixture_server::{WAIT, wait_line};
use xrf_game_settings::GameSettingsStore;
use xrf_logging::{LogFilter, LogLevels};
use xrf_renderer_contract::RenderCaptureCopy;

use crate::control::read::declared::game_control_sound_read::GameControlSoundRead;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::control::read::game_reads::GameReads;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panels::GamePanels;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
pub(crate) use crate::fixtures::fixture_tools::{screenshot_metadata, screenshot_saved};
use crate::game_tools::GameTools;
use crate::overlay::game_tools_content::GameToolsContent;
use crate::overlay::game_tools_drawer::GameToolsDrawer;
use crate::overlay::game_tools_taken::GameToolsTaken;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;
use crate::read::status::game_status_shown::GameStatusShown;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;

/// Empty set of drawn kinds, for contexts that draw nothing.
pub(crate) static NOTHING_DRAWN: BTreeSet<GameDrawKind> = BTreeSet::new();

/// Context of a run before it plays, for panel contexts.
pub(crate) static RUN: LazyLock<GameRunContext> = LazyLock::new(|| GameRunContext::new(create_run_info()));

/// Creates a panel context over `settings` and `frame_times` with stub views and no game, for a test to override
/// fields.
pub(crate) fn create_lent<'a>(
  settings: &'a GameSettingsStore,
  frame_times: &'a Mutex<GameFrameTimes>,
) -> GamePanelContext<'a> {
  GamePanelContext {
    run: &RUN,
    cache: None,
    settings,
    frame_times,
    hitches: GameHitchCounts::default(),
    weather_view: &StubView,
    pick_view: &StubView,
    memory_view: &StubView,
    sound_view: &StubView,
    game_loop: None,
    pace: None,
    weather: None,
    audio: None,
    alife_history: None,
    frame_report: None,
    device: None,
    click: None,
    inspected: None,
    process_memory: None,
    main_times: &UNTIMED,
    items: None,
    item_icons: None,
    now: Instant::now(),
  }
}

/// Creates a running game's status on `shore` with seed 7 and cycle `w_clear1`, without a frame or recording.
pub(crate) fn presentation_status_game() -> GamePresentationStatusGame {
  GamePresentationStatusGame {
    level: String::from("shore"),
    levels: vec![GameStreamedLevel {
      name: String::from("shore"),
      state: GameLevelStreamingState::Active,
    }],
    seed: 7,
    sim_state: LoopPace::Running,
    weather_cycle: Some(String::from("w_clear1")),
    latest: None,
    previous: None,
    record_path: None,
    replay_path: None,
    is_replaying: false,
  }
}

/// Creates a development run's presentation status for `game`, or for the open menu when there is none.
///
/// The view follows the actor without a camera, nothing is drawn, tools mode is off and window input plays.
pub(crate) fn presentation_status(game: Option<GamePresentationStatusGame>) -> GamePresentationStatus {
  GamePresentationStatus {
    at: Instant::now(),
    flow: if game.is_some() {
      GameFlowStage::Playing
    } else {
      GameFlowStage::Menu
    },
    is_menu_open: game.is_none(),
    game,
    view: GamePresentationStatusView {
      view_target: GameViewTarget::Actor,
      camera: None,
      drawn: BTreeSet::new(),
      hud_hidden: BTreeSet::new(),
      debug_view: GameDebugView::Final,
      gpu_losses: 0,
    },
    tools: GamePresentationStatusTools::default(),
    is_window_input: true,
    is_background: false,
    is_drawn_hidden: false,
    is_offscreen: false,
    is_development: true,
  }
}

/// Creates the console of `tools` as `GameTools::create_console` does, with log levels from the default rules.
pub(crate) fn tools_console(tools: &GameTools) -> GameConsole {
  tools.create_console(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Creates the same console over tools' state that no test reads.
pub(crate) fn console() -> GameConsole {
  tools_console(&GameTools::default())
}

/// Assembles the played console as the root does: presentation's commands and the tools' over one state.
impl GamePlayedAssembly for GameTools {
  fn create_console(&self) -> GameConsole {
    tools_console(self)
  }
}

/// Played console with the tools' commands and state.
pub(crate) type Played = GamePlayedFixture<GameTools>;

/// Returns the open panels of `tools`, borrowed until dropped.
pub(crate) fn panels(tools: &GameTools) -> Ref<'_, GamePanels> {
  Ref::map(tools.state.borrow(), |state| &state.panels)
}

/// Returns the open panels of `tools` for changes, borrowed until dropped.
pub(crate) fn panels_mut(tools: &GameTools) -> RefMut<'_, GamePanels> {
  RefMut::map(tools.state.borrow_mut(), |state| &mut state.panels)
}

/// Creates a `width` by `height` frame copy (`screenshot_frame`), as the renderer sends it before it is read.
pub(crate) fn screenshot_copy(width: u32, height: u32) -> RenderCaptureCopy {
  RenderCaptureCopy::new(move || Ok(screenshot_frame(width, height)))
}

/// Creates a `kind` screenshot job for `place` on `shore` at [`SCREENSHOT_TIME`], with its frame and answer channels.
pub(crate) fn screenshot_job(kind: GameScreenshotKind, place: GameScreenshotPlace) -> GameScreenshotJobFixture {
  let (frame, frame_taken): (
    Sender<XrfResult<RenderCaptureCopy>>,
    Receiver<XrfResult<RenderCaptureCopy>>,
  ) = mpsc::channel();
  let (reply, answer): (Sender<GameScreenshotAnswer>, Receiver<GameScreenshotAnswer>) = mpsc::channel();

  GameScreenshotJobFixture {
    job: GameScreenshotJob {
      frame: frame_taken,
      name: GameScreenshotName {
        place,
        time: SCREENSHOT_TIME,
        level: Some(String::from("shore")),
      },
      metadata: screenshot_metadata(kind),
      asked: Instant::now(),
      reply,
    },
    frame,
    answer,
  }
}

/// 14:03:22 on 30 November 2026.
pub(crate) const SCREENSHOT_TIME: GameScreenshotTime = GameScreenshotTime {
  local: jiff::civil::datetime(2026, 11, 30, 14, 3, 22, 0),
};

/// Screenshot job with the channels a test drives it by.
pub(crate) struct GameScreenshotJobFixture {
  /// Job for the writer.
  pub job: GameScreenshotJob,
  /// Sender of the frame, in place of the renderer.
  pub frame: Sender<XrfResult<RenderCaptureCopy>>,
  /// Receiver of the writer's answer.
  pub answer: Receiver<GameScreenshotAnswer>,
}

/// Waits for the writer's answer, failing after `wait`.
pub(crate) fn wait_screenshot(answer: &Receiver<GameScreenshotAnswer>, wait: Duration) -> GameScreenshotAnswer {
  answer.recv_timeout(wait).expect("the writer answers within its wait")
}

/// View of the overlay host tests: 1280 by 720 points, one pixel each.
pub(crate) const OVERLAY_VIEW: OverlayView = OverlayView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

/// Overlay host and the tools' drawer, joined as `GameToolsOverlay` joins them on the game's overlay.
pub(crate) struct ToolsHost {
  pub host: OverlayHost,
  pub drawer: GameToolsDrawer,
}

impl Default for ToolsHost {
  /// Creates the host with the tools' setup and the drawer shut.
  fn default() -> Self {
    Self {
      host: OverlayHost::new(GameToolsDrawer::SETUP),
      drawer: GameToolsDrawer::default(),
    }
  }
}

impl ToolsHost {
  /// Offers `event` to the tools' keys, then to the host under the game's `holds` with the drawer's.
  ///
  /// Escape that closes the drawer's hold steps the drawer back.
  pub(crate) fn take(&mut self, event: &PlatformEvent, view: OverlayView, holds: OverlayHolds) -> OverlayTaken {
    if self.drawer.take_key(event, &mut self.host) != GameToolsTaken::Passed {
      return OverlayTaken::Kept;
    }

    match self.host.take(event, view, self.drawer.hold(holds)) {
      OverlayTaken::CloseAsked(OverlayHold::Drawer) => {
        self.drawer.step_back(&mut self.host);

        OverlayTaken::Kept
      }
      taken => taken,
    }
  }

  /// Takes the clipboard text of the last build: a field's selection, else the drawer's shown rows.
  pub(crate) fn take_copied(&mut self) -> Option<String> {
    match self.host.take_copied()? {
      OverlayCopy::Text(text) => Some(text),
      OverlayCopy::Unselected => self.drawer.format_shown(),
    }
  }
}

/// Builds one frame of `overlay` on `host` with the tools' `devtools` and none of the player's parts.
pub(crate) fn build_tools(
  host: &mut OverlayHost,
  overlay: OverlayBuild<'_>,
  devtools: DevtoolsBuild<'_>,
) -> OverlayFrame {
  let holds: OverlayHolds = OverlayHolds {
    is_drawer: devtools.layer.is_open(),
    ..overlay.holds
  };

  GameOverlayContent {
    tools: Some(Box::new(GameToolsContent {
      devtools: DevtoolsBuild {
        is_tools: holds.is_tools,
        ..devtools
      },
    })),
    main_menu: None,
    saves: None,
    player: None,
  }
  .build(host, OverlayBuild { holds, ..overlay })
}

/// Reads of the control endpoint with their own sound read.
pub(crate) struct ReadsFixture {
  reads: GameReads,
  sound: GameSoundRead,
}

impl Default for ReadsFixture {
  fn default() -> Self {
    Self {
      reads: GameReads::default(),
      sound: GameSoundRead::every(GameControlSoundRead::PERIOD),
    }
  }
}

impl ReadsFixture {
  /// Runs the read `name` with `values` over `context`, with `show` for the status read.
  pub(crate) fn read(
    &mut self,
    name: &str,
    values: Value,
    context: &GamePanelContext<'_>,
    show: impl Fn() -> GameStatusShown,
  ) -> GameReadReply {
    self.reads.run(
      name,
      &values,
      &mut GameReadLine {
        context,
        show: &show,
        sound: &mut self.sound,
      },
    )
  }
}
