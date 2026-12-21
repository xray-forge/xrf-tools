//! The tools' test fixtures: lends of panels, the console with the tools' commands, the presentation status,
//! screenshots and the tools' half of the overlay on its host, over this crate's shared fixtures, presentation's and
//! the server's, which it passes on.

use std::cell::{Ref, RefMut};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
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
use xrf_game_presentation::{
  GameConsole, GameFrameTimes, GameLevelStreamingState, GameOverlayContent, GameScreenshotAnswer, GameScreenshotKind,
  GameScreenshotPlace, GameSoundRead, GameStreamedLevel, GameViewTarget,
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

/// Empty overlay set for lends that read nothing of it.
pub(crate) static NOTHING_DRAWN: BTreeSet<GameDrawKind> = BTreeSet::new();

/// Creates a panel lend with no game, stub views, no click, nothing inspected and no memory read, over `settings` and
/// `frame_times`, for a test to override fields.
pub(crate) fn create_lent<'a>(
  settings: &'a GameSettingsStore,
  frame_times: &'a Mutex<GameFrameTimes>,
) -> GamePanelContext<'a> {
  GamePanelContext {
    settings,
    frame_times,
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

/// Creates the running game status: `zaton`, seed 7, running, cycle `w_clear1`, no frame yet, live and not recording.
pub(crate) fn presentation_status_game() -> GamePresentationStatusGame {
  GamePresentationStatusGame {
    level: String::from("zaton"),
    levels: vec![GameStreamedLevel {
      name: String::from("zaton"),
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

/// Creates a presentation status now with `game` played or none, the menu then showing: actor view without a camera,
/// nothing drawn, normal picture, tools off and window input playing, in a development run.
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
    },
    tools: GamePresentationStatusTools::default(),
    is_window_input: true,
    is_background: false,
    is_drawn_hidden: false,
    is_offscreen: false,
    is_development: true,
  }
}

/// Creates the game console of `tools`, their commands with presentation's and log commands from the default rules,
/// installed nowhere, as the root's run assembles it (`GameTools::create_console`).
pub(crate) fn tools_console(tools: &GameTools) -> GameConsole {
  tools.create_console(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Creates the game console as `tools_console` does, over tools state no test reads.
pub(crate) fn console() -> GameConsole {
  tools_console(&GameTools::default())
}

/// The console played as the root's run assembles it: presentation's commands and the tools', over the tools' state.
impl GamePlayedAssembly for GameTools {
  fn create_console(&self) -> GameConsole {
    tools_console(self)
  }
}

/// A console played with the tools' commands and state.
pub(crate) type Played = GamePlayedFixture<GameTools>;

/// Returns the open panels of `tools`, borrowed until dropped.
pub(crate) fn panels(tools: &GameTools) -> Ref<'_, GamePanels> {
  Ref::map(tools.state.borrow(), |state| &state.panels)
}

/// Returns the open panels of `tools`, to change, borrowed until dropped.
pub(crate) fn panels_mut(tools: &GameTools) -> RefMut<'_, GamePanels> {
  RefMut::map(tools.state.borrow_mut(), |state| &mut state.panels)
}

/// Creates a `width` by `height` frame (`screenshot_frame`) as the renderer hands it over, yet to be read.
pub(crate) fn screenshot_copy(width: u32, height: u32) -> RenderCaptureCopy {
  RenderCaptureCopy::new(move || Ok(screenshot_frame(width, height)))
}

/// Creates a `kind` screenshot job filed at `place` on `zaton` at 14:03:22 on 30 November 2026, asked now, with its
/// frame and answer channels.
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
        level: Some(String::from("zaton")),
      },
      metadata: screenshot_metadata(kind),
      asked: Instant::now(),
      reply,
    },
    frame,
    answer,
  }
}

/// 14:03:22 on 30 November 2026 on the machine clock.
pub(crate) const SCREENSHOT_TIME: GameScreenshotTime = GameScreenshotTime {
  year: 2026,
  month: 11,
  day: 30,
  hour: 14,
  minute: 3,
  second: 22,
};

/// Screenshot job with the channels a test drives it by.
pub(crate) struct GameScreenshotJobFixture {
  /// Job for the writer.
  pub job: GameScreenshotJob,
  /// Frame sender the test answers as the renderer would.
  pub frame: Sender<XrfResult<RenderCaptureCopy>>,
  /// Answer receiver the writer answers on.
  pub answer: Receiver<GameScreenshotAnswer>,
}

/// Polls `answer` until the writer answers, failing after `wait`.
pub(crate) fn wait_screenshot(answer: &Receiver<GameScreenshotAnswer>, wait: Duration) -> GameScreenshotAnswer {
  answer.recv_timeout(wait).expect("the writer answers within its wait")
}

/// The overlay's view in the tests of its host: 1280 by 720 points, a point a pixel.
pub(crate) const OVERLAY_VIEW: OverlayView = OverlayView {
  width: 1280,
  height: 720,
  scale: 1.0,
  pixel_density: 1.0,
};

/// The game's overlay host and the tools' drawer, joined as the game's overlay joins them through its hooks
/// (`GameOverlay`, `GameToolsOverlay`): the tools' keys read first, then the host's input under the game's holds with
/// the drawer's, Escape asking the drawer closed stepping it back, and a copy with nothing selected taking the drawer's
/// rows.
pub(crate) struct ToolsHost {
  pub host: OverlayHost,
  pub drawer: GameToolsDrawer,
}

impl Default for ToolsHost {
  /// The host set up for the tools, the drawer shut.
  fn default() -> Self {
    Self {
      host: OverlayHost::new(GameToolsDrawer::SETUP),
      drawer: GameToolsDrawer::default(),
    }
  }
}

impl ToolsHost {
  /// Takes `event` in `view` under the game's `holds`: kept where it is one of the tools' keys, else as the host takes
  /// it with the drawer's hold, Escape asking the drawer closed stepping it back and keeping the key.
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

  /// Takes the clipboard text the last build left: a field's selection, else the drawer's shown rows when a copy had
  /// nothing selected; nothing showing leaves the clipboard as it was.
  pub(crate) fn take_copied(&mut self) -> Option<String> {
    match self.host.take_copied()? {
      OverlayCopy::Text(text) => Some(text),
      OverlayCopy::Unselected => self.drawer.format_shown(),
    }
  }
}

/// Builds one frame of `overlay` on `host` as the game's overlay builds with the tools and none of the player's parts:
/// `devtools` lent to the top, corner and panel stages, the drawer's hold its layer's and tools mode as
/// `overlay.holds` say.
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

/// The control endpoint's reads with its own sound read, run as its layer runs them.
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
  /// Runs the read `name` with `values` over `context` and what `show` assembles for a status.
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
