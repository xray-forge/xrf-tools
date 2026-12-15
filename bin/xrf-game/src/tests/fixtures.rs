//! Presentation's test fixtures: stub views, lends of panels and the console, the presentation status, screenshots,
//! window events, audio and the tools' half of the overlay on its host, over the simulation's own fixtures in
//! `fixture_states`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, LazyLock, Mutex};
use std::task::Waker;
use std::time::{Duration, Instant};

use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};
use xrf_error::XrfResult;
use xrf_game_command::CommandValues;
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_contract::Difficulty;
use xrf_game_devtools::DevtoolsBuild;
use xrf_game_loop::{GameLoop, LoopPace};
use xrf_game_movement::MovementCamera;
use xrf_game_overlay::{
  OverlayBuild, OverlayCopy, OverlayFrame, OverlayHold, OverlayHolds, OverlayHost, OverlayTaken, OverlayView,
  OverlayViewClick,
};
use xrf_game_platform::{PlatformEvent, PlatformEventKind};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_game_state::GameState;
use xrf_game_ui::UiMainMenuAsk;
use xrf_logging::{LogFilter, LogLevels};
use xrf_renderer_contract::{RenderCapture, RenderMemoryReport, RenderPick};
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::console::game_console::GameConsole;
use crate::input::game_window_input::GameWindowInput;
use crate::layer::game_extensions::GameExtensions;
use crate::overlay::game_overlay_content::GameOverlayContent;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_camera_reading::GameCameraReading;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_memory_view::GameMemoryView;
use crate::render::game_pick_view::GamePickView;
use crate::run::game_flow_stage::GameFlowStage;
use crate::run::game_run::GameRun;
use crate::run::game_tools::GameTools;
use crate::screen::game_main_menu::GameMainMenu;
use crate::sound::game_sound_view::GameSoundView;
use crate::tools::devtools::game_panel_context::GamePanelContext;
use crate::tools::devtools::game_panels::GamePanels;
use crate::tools::draw::game_debug_view::GameDebugView;
use crate::tools::draw::game_draw_kind::GameDrawKind;
use crate::tools::overlay::game_tools_content::GameToolsContent;
use crate::tools::overlay::game_tools_drawer::GameToolsDrawer;
use crate::tools::overlay::game_tools_taken::GameToolsTaken;
use crate::tools::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::tools::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::tools::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::tools::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;
use crate::tools::screenshot::file::game_screenshot_directories::GameScreenshotDirectories;
use crate::tools::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::tools::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::tools::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::tools::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::tools::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::tools::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::tools::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::tools::screenshot::game_screenshot_saved::GameScreenshotSaved;
use crate::tools::timing::game_main_times::GameMainTimes;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_view_target::GameViewTarget;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// Unchanged camera manager for lends that read nothing of it.
pub(crate) static ACTOR_VIEW: LazyLock<Arc<GameCameraManager>> =
  LazyLock::new(|| Arc::new(GameCameraManager::default()));

/// Empty overlay set for lends that read nothing of it.
pub(crate) static NOTHING_DRAWN: BTreeSet<GameDrawKind> = BTreeSet::new();

/// Main thread times with nothing timed, for lends.
pub(crate) static UNTIMED: LazyLock<GameMainTimes> = LazyLock::new(GameMainTimes::default);

/// Empty A-Life history for lends that read nothing of it.
pub(crate) static NOTHING_TOLD: LazyLock<GameAlifeHistory> = LazyLock::new(GameAlifeHistory::default);

/// View double that plays and reports no weather, picks nothing and shows no level to hear.
pub(crate) struct StubView;

impl GameWeatherView for StubView {
  fn play_weather(&self, _: WorldWeatherPlay, _: WorldWeatherTransition) {}

  fn play_weather_effect(&self, _: Option<&str>) {}

  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    None
  }
}

impl GamePickView for StubView {
  fn pick(&self, _: OverlayViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(Ok(RenderPick { frame: 0, hit: None }));

    answer
  }
}

impl GameMemoryView for StubView {
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(None);

    answer
  }
}

impl GameSoundView for StubView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    None
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}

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
    main_times: Some(&UNTIMED),
    items: None,
    item_icons: None,
    now: Instant::now(),
  }
}

/// Creates the running game status: `zaton`, seed 7, running, cycle `w_clear1`, no frame yet, live and not recording.
pub(crate) fn presentation_status_game() -> GamePresentationStatusGame {
  GamePresentationStatusGame {
    level: String::from("zaton"),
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
      debug_view: GameDebugView::Final,
    },
    tools: GamePresentationStatusTools::default(),
    is_window_input: true,
    is_background: false,
    is_drawn_hidden: false,
    is_development: true,
  }
}

/// Creates the play lend for a console line over `settings`, `extensions` and `window_input`, with a game played in a
/// development run.
pub(crate) fn lend_play<'a>(
  settings: &'a mut GameSettingsStore,
  extensions: &'a mut GameExtensions,
  window_input: &'a mut GameWindowInput,
) -> GameConsolePlay<'a> {
  GameConsolePlay {
    settings,
    window_input,
    extensions,
    flow: GameFlowStage::Playing,
    levels: Vec::new(),
    is_development: true,
  }
}

/// Creates the extensions the game is assembled with (`GameTools::start`): nothing open, nothing timed and a screenshot
/// writer filing nowhere, which no console test reaches, as each takes the asks itself.
pub(crate) fn extensions() -> GameExtensions {
  GameTools::start(GameScreenshotDirectories::default(), Waker::noop().clone()).expect("the tools start")
}

/// Returns the open panels among `extensions`, which the assembly always inserts.
pub(crate) fn panels(extensions: &GameExtensions) -> &GamePanels {
  extensions.get::<GamePanels>().expect("the assembly inserts the panels")
}

/// Creates the game console with the tools' commands and log commands from the default rules, installed nowhere.
pub(crate) fn console() -> GameConsole {
  GameRun::create_console(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Runs `line` in `console` with default settings, panels and window input, plus `game_loop` with still weather and
/// music and `camera_manager` when it runs.
pub(crate) fn run_line(
  console: &mut GameConsole,
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  line: &str,
) -> ConsoleReply {
  run_lent(game_loop, camera_manager, |play, game| {
    console.execute(play, game, line)
  })
}

/// Runs command `name` with `values` in `console`, as the bridge calls an exposed command, against what `run_line`
/// lends a line.
pub(crate) fn run_values(
  console: &mut GameConsole,
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  name: &str,
  values: &CommandValues,
) -> ConsoleReply {
  run_lent(game_loop, camera_manager, |play, game| {
    console.execute_values(play, game, name, values)
  })
}

/// Runs `execute` against default settings, panels and window input, plus `game_loop` with still weather and music and
/// `camera_manager` when it runs.
fn run_lent(
  game_loop: Option<&GameLoop<GameState>>,
  camera_manager: &Arc<GameCameraManager>,
  execute: impl FnOnce(GameConsolePlay<'_>, Option<GameConsoleGame<'_>>) -> ConsoleReply,
) -> ConsoleReply {
  let mut settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut extensions: GameExtensions = extensions();
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut weather: GameWeather = GameWeather::default();
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  execute(
    lend_play(&mut settings, &mut extensions, &mut window_input),
    game_loop.map(|game_loop| GameConsoleGame {
      game_loop,
      alife_history: &NOTHING_TOLD,
      weather: GameConsoleWeather {
        weather: &mut weather,
        view: &StubView,
      },
      music: GameConsoleMusic { view: &StubView },
      frame_times: &frame_times,
      camera_manager,
    }),
  )
}

/// Polls `reply` until answered, as play does each frame, failing after five seconds.
pub(crate) fn wait_line(reply: &mut ConsoleReply) -> ConsoleAnswer {
  let deadline: Instant = Instant::now() + Duration::from_secs(5);

  loop {
    if let Some(answer) = reply.try_answer(Instant::now()) {
      return answer.clone();
    }

    assert!(Instant::now() < deadline, "the reply never came");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Lists every line the main menu's buttons send, over a game and over none, its Start and New game at each
/// difficulty.
pub(crate) fn list_menu_lines() -> Vec<String> {
  [true, false]
    .into_iter()
    .flat_map(|is_over_game| {
      Difficulty::ALL
        .into_iter()
        .flat_map(move |difficulty| GameMainMenu::create_items(is_over_game, difficulty))
    })
    .filter_map(|item| match item.ask {
      UiMainMenuAsk::Line(line) => Some(line),
      UiMainMenuAsk::Saves | UiMainMenuAsk::Difficulty => None,
    })
    .collect()
}

/// Creates an audio server playing to no device, its control thread answering as in the game.
pub(crate) fn silent_audio() -> AudioServer {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());

  AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the audio control starts")
}

/// Creates a window event of `kind` 7 ms into the run.
pub(crate) fn window_event(kind: PlatformEventKind) -> PlatformEvent {
  PlatformEvent {
    at: Duration::from_millis(7),
    kind,
  }
}

/// Returns `micros` microseconds.
pub(crate) fn micros(micros: u64) -> Duration {
  Duration::from_micros(micros)
}

/// Returns `list` as owned names.
pub(crate) fn names(list: &[&str]) -> Vec<String> {
  list.iter().map(|name| String::from(*name)).collect()
}

/// Creates the metadata of a `kind` shot on `zaton` at tick 597 with no frame reported: every field set, or null when
/// unknown.
pub(crate) fn screenshot_metadata(kind: GameScreenshotKind) -> GameScreenshotMetadata {
  GameScreenshotMetadata {
    kind: kind.get_name(),
    level: Some(String::from("zaton")),
    taken_at_utc: String::from("2026-11-30T13:03:22.250Z"),
    game_absent: None,
    tick: Some(597),
    time_of_day: Some(String::from("09:00")),
    time_of_day_s: Some(32_400.0),
    time_factor: Some(10.0),
    game_elapsed_ms: Some(5_970),
    seed: Some(7),
    is_paused: Some(true),
    is_replaying: Some(false),
    weather_cycle: Some(String::from("w_clear1")),
    view: "free",
    camera: Some(GameCameraReading::of(&MovementCamera::default())),
    is_developer_layer_shown: kind.is_tools(),
    drawn: vec![GameDrawKind::Squads.get_name()],
    is_drawn_shown: kind.is_tools(),
    debug_view: "off",
    drawn_width_px: None,
    drawn_height_px: None,
    render_width_px: None,
    render_height_px: None,
    antialiasing: None,
    frame_report_absent: Some("the renderer reported no frame yet"),
    version: "0.1.0",
    build_profile: "debug",
  }
}

/// Creates a `kind` screenshot job filed at `place` on `zaton` at 14:03:22 on 30 November 2026, asked now, with its
/// frame and answer channels.
pub(crate) fn screenshot_job(kind: GameScreenshotKind, place: GameScreenshotPlace) -> GameScreenshotJobFixture {
  let (frame, frame_taken): (Sender<XrfResult<RenderCapture>>, Receiver<XrfResult<RenderCapture>>) = mpsc::channel();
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
  pub frame: Sender<XrfResult<RenderCapture>>,
  /// Answer receiver the writer answers on.
  pub answer: Receiver<GameScreenshotAnswer>,
}

/// Screenshot a console line asked of play: kind and filing place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotAskedFixture {
  /// Picture content.
  pub kind: GameScreenshotKind,
  /// Filing place.
  pub place: GameScreenshotPlace,
}

/// Creates a saved `kind` screenshot on `zaton`, 3840 by 2160 pixels.
pub(crate) fn screenshot_saved(kind: GameScreenshotKind) -> GameScreenshotSaved {
  GameScreenshotSaved {
    path: PathBuf::from("screenshots").join("ss_2026-11-30_14-03-22_(zaton).png"),
    width_px: 3840,
    height_px: 2160,
    size_bytes: 14_123_456,
    metadata: serde_json::to_value(screenshot_metadata(kind)).expect("the metadata as JSON"),
  }
}

/// Creates a `width` by `height` frame readback with red as column and green as row, as the renderer answers it.
pub(crate) fn screenshot_frame(width: u32, height: u32) -> RenderCapture {
  RenderCapture {
    width,
    height,
    pixels: (0..height)
      .flat_map(|row| (0..width).flat_map(move |column| [column as u8, row as u8, 128, 255]))
      .collect(),
    frame: 42,
  }
}

/// Returns an emptied directory for test `name` under the system temporary directory.
pub(crate) fn temporary_directory(name: &str) -> PathBuf {
  let directory: PathBuf = std::env::temp_dir().join(format!("xrf-game-{name}-{}", std::process::id()));
  let _ = fs::remove_dir_all(&directory);

  directory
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
/// the drawer's, Escape asking the drawer closed shutting it, and a copy with nothing selected taking the drawer's rows.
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
  /// it with the drawer's hold, Escape asking the drawer closed shutting it and keeping the key.
  pub(crate) fn take(&mut self, event: &PlatformEvent, view: OverlayView, holds: OverlayHolds) -> OverlayTaken {
    if self.drawer.take_key(event, &mut self.host) != GameToolsTaken::Passed {
      return OverlayTaken::Kept;
    }

    match self.host.take(event, view, self.drawer.hold(holds)) {
      OverlayTaken::CloseAsked(OverlayHold::Drawer) => {
        self.drawer.set_open(false, &mut self.host);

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
