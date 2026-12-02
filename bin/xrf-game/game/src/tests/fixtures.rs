use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

use xrf_audio::{AudioEngineParts, AudioEngineSettings, AudioEvent, AudioServer};
use xrf_error::XrfResult;
use xrf_game_alife::{Alife, AlifeData, AlifeHooks, AlifeSettings};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_developer::DeveloperViewClick;
use xrf_game_loop::{GameLoop, LoopClock, LoopFrame, LoopPace, LoopSession, LoopStepper, LoopWitness};
use xrf_game_movement::{
  Movement, MovementCamera, MovementInputState, MovementMode, MovementModes, WalkMode, WalkStance,
};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_gamemtl::GameMtlFile;
use xrf_level::{LevelCformFace, LevelCformGeometry};
use xrf_logging::{LogFilter, LogLevels};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;
use xrf_physics::{PhysicsLevel, PhysicsWorld};
use xrf_renderer::{RenderCapture, RenderPick};
use xrf_spawn::ClsId;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldWeatherPlay, WorldWeatherReport, WorldWeatherTransition};

use crate::console::game_console::GameConsole;
use crate::console::lent::game_console_game::GameConsoleGame;
use crate::console::lent::game_console_music::GameConsoleMusic;
use crate::console::lent::game_console_play::GameConsolePlay;
use crate::console::lent::game_console_weather::GameConsoleWeather;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panels::GamePanels;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::input::game_window_input::GameWindowInput;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::read::game_camera_reading::GameCameraReading;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;
use crate::render::game_frame_times::GameFrameTimes;
use crate::render::game_pick_view::GamePickView;
use crate::screenshot::file::game_screenshot_name::GameScreenshotName;
use crate::screenshot::file::game_screenshot_place::GameScreenshotPlace;
use crate::screenshot::file::game_screenshot_time::GameScreenshotTime;
use crate::screenshot::game_screenshot_answer::GameScreenshotAnswer;
use crate::screenshot::game_screenshot_job::GameScreenshotJob;
use crate::screenshot::game_screenshot_kind::GameScreenshotKind;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::screenshot::game_screenshot_saved::GameScreenshotSaved;
use crate::sound::game_sound_view::GameSoundView;
use crate::state::game_command::GameCommand;
use crate::state::game_frame::GameFrame;
use crate::state::game_level_state::GameLevelState;
use crate::state::game_progress::GameProgress;
use crate::state::game_state::GameState;
use crate::time::game_clock::GameClock;
use crate::time::game_time::GameTime;
use crate::timing::game_main_times::GameMainTimes;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_view::GameWeatherView;

/// Counts the commands each tick takes, as a recording writes them, so a test tells that what it ran sent the loop
/// nothing to record.
pub(crate) struct CommandCount(pub Arc<AtomicUsize>);

impl LoopWitness<GameState> for CommandCount {
  fn see_commands(&mut self, _: u64, commands: &[GameCommand]) {
    self.0.fetch_add(commands.len(), Ordering::Relaxed);
  }

  fn see_step(&mut self, _: &LoopStepper<GameState>) {}
}

/// A viewpoint following the actor that no test changes, for what a lend needs and reads nothing of.
pub(crate) static ACTOR_VIEW: LazyLock<Arc<GameViewpoint>> = LazyLock::new(|| Arc::new(GameViewpoint::default()));

/// Nothing drawn into the view, for what a lend needs and reads nothing of.
pub(crate) static NOTHING_DRAWN: BTreeSet<GameDrawKind> = BTreeSet::new();

/// A main thread that timed nothing yet, for what a lend needs.
pub(crate) static UNTIMED: LazyLock<GameMainTimes> = LazyLock::new(GameMainTimes::default);

/// A history A-Life told nothing into, for what a lend needs and reads nothing of.
pub(crate) static NOTHING_TOLD: LazyLock<GameAlifeHistory> = LazyLock::new(GameAlifeHistory::default);

/// A view that plays no weather and reports none, draws nothing a pick meets and shows no level to hear, for what asks
/// nothing of it.
pub(crate) struct StillView;

impl GameWeatherView for StillView {
  fn play_weather(&self, _: WorldWeatherPlay, _: WorldWeatherTransition) {}

  fn play_weather_effect(&self, _: Option<&str>) {}

  fn get_weather_report(&self) -> Option<WorldWeatherReport> {
    None
  }
}

impl GamePickView for StillView {
  fn pick(&self, _: DeveloperViewClick) -> Receiver<XrfResult<RenderPick>> {
    let (reply, answer) = mpsc::channel();

    // The receiver holds the answer whatever becomes of the sender.
    let _ = reply.send(Ok(RenderPick { frame: 0, hit: None }));

    answer
  }
}

impl GameSoundView for StillView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    None
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}

/// What a build lends the panels with no game running, the views still, no click, nothing inspected and no memory read,
/// over `settings` and `frame_times`, at the instant it is made: what a test spreads its own fields over.
pub(crate) fn create_lent<'a>(
  settings: &'a GameSettingsStore,
  frame_times: &'a Mutex<GameFrameTimes>,
) -> GamePanelLent<'a> {
  GamePanelLent {
    settings,
    frame_times,
    weather_view: &StillView,
    pick_view: &StillView,
    sound_view: &StillView,
    game_loop: None,
    pace: None,
    weather: None,
    audio: None,
    alife_history: None,
    frame_report: None,
    click: None,
    inspected: None,
    process_memory: None,
    main_times: &UNTIMED,
    now: Instant::now(),
  }
}

/// The loop's frame of `tick` at nine in the morning, ten game seconds a second, the camera at the origin, ten game
/// milliseconds a tick since the game began.
pub(crate) fn latest_frame(tick: u64) -> LoopFrame<GameFrame> {
  LoopFrame {
    tick,
    state: GameFrame {
      camera: MovementCamera::default(),
      teleports: 0,
      held: MovementInputState::default(),
      feet: Vec3::ZERO,
      mode: MovementMode::Fly,
      stance: WalkStance::Standing,
      gait: None,
      ground: None,
      time_of_day: 9.0 * 3600.0,
      elapsed: tick * 10,
      time_factor: 10.0,
      poses: Vec::new(),
    },
  }
}

/// The running game's side of a presentation status: `zaton` made with seed 7, running, the cycle `w_clear1` asked,
/// no frame yet, live and recording nothing.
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

/// Where the game stands with `game` running, or none, now: the view on the actor with no camera drawn yet, nothing
/// drawn into it, the normal picture, tools mode off with nothing open, and the window's input playing.
pub(crate) fn presentation_status(game: Option<GamePresentationStatusGame>) -> GamePresentationStatus {
  GamePresentationStatus {
    at: Instant::now(),
    game,
    view: GamePresentationStatusView {
      followed: GameFollowed::Actor,
      camera: None,
      drawn: BTreeSet::new(),
      debug_view: GameDebugView::Final,
    },
    tools: GamePresentationStatusTools::default(),
    is_window_input: true,
  }
}

/// What play lends a console line over `settings`, `panels` and `window_input`, the main thread timing nothing yet.
pub(crate) fn lend_play<'a>(
  settings: &'a mut GameSettingsStore,
  panels: &'a mut GamePanels,
  window_input: &'a mut GameWindowInput,
) -> GameConsolePlay<'a> {
  GameConsolePlay {
    settings,
    panels,
    window_input,
    main_times: &UNTIMED,
  }
}

/// The game's console, its log commands setting levels started from the default rules and installed nowhere.
pub(crate) fn console() -> GameConsole {
  GameConsole::new(Arc::new(LogLevels::new(LogFilter::without_directives())))
}

/// Runs `line` in `console` lent default settings, panels and window input, and, where `game_loop` runs, that loop with
/// a still weather and music and `viewpoint`: for a line that reads nothing else of play.
pub(crate) fn run_line(
  console: &mut GameConsole,
  game_loop: Option<&GameLoop<GameState>>,
  viewpoint: &Arc<GameViewpoint>,
  line: &str,
) -> ConsoleReply {
  let mut settings: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let mut panels: GamePanels = GamePanels::default();
  let mut window_input: GameWindowInput = GameWindowInput::default();
  let mut weather: GameWeather = GameWeather::default();
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  console.execute(
    lend_play(&mut settings, &mut panels, &mut window_input),
    game_loop.map(|game_loop| GameConsoleGame {
      game_loop,
      alife_history: &NOTHING_TOLD,
      weather: GameConsoleWeather {
        weather: &mut weather,
        view: &StillView,
      },
      music: GameConsoleMusic { view: &StillView },
      frame_times: &frame_times,
      viewpoint,
    }),
    line,
  )
}

/// Polls `reply` until it is answered, as play polls it each frame, failing past five seconds.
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

/// A loop stepping `state` in `session`, ticking at the game's rate from now.
pub(crate) fn start_loop(state: GameState, session: LoopSession<GameState>) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, session).expect("the loop starts")
}

/// An audio server playing to no device, its control thread answering as the game's does.
pub(crate) fn silent_audio() -> AudioServer {
  let AudioEngineParts { engine, .. } = AudioEngineParts::new(AudioEngineSettings::default());

  AudioServer::start_on(engine, None, |_: AudioEvent| {}).expect("the audio control starts")
}

/// The level the tests' objects stand on, which the game plays.
pub(crate) const LEVEL: u8 = 108;

/// The level the tests' spawn stands the player on: another than the one played, as a tree's spawn may put its actor,
/// so the start's teleport of the player is what puts it on the level played.
pub(crate) const SPAWN_LEVEL: u8 = 12;

/// How many stalkers stand in the field.
pub(crate) const STALKERS: u16 = 50;

/// The player's object, past the field of stalkers.
pub(crate) fn player_id() -> ObjectId {
  ObjectId::of_index(u32::from(STALKERS))
}

pub(crate) fn record(name: String, class: ClsId, position: Vec3, spawn_id: u16) -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name,
    class,
    position,
    direction: Vec3::Z,
    game_vertex: Some(0),
    level_vertex: Some(0),
    story_id: None,
    spawn_id,
    switching: ObjectSwitching::ByDistance,
  }
}

/// A new game on a field of objects every 20 m along `+z` on one level, the player, whom the spawn stood on another,
/// teleported to it as a new game's start teleports it, flying at the origin looking along them, in a physics world
/// holding nothing.
pub(crate) fn state() -> GameState {
  state_on(
    PhysicsWorld::new().expect("a world"),
    Movement::new(
      MovementCamera::default(),
      MovementMode::default(),
      MovementModes::default(),
    ),
  )
}

/// The same new game on foot: the player standing at the origin of a floor at `y = 0`, 400 m across, looking along
/// the field.
pub(crate) fn walking_state() -> GameState {
  let eye: f32 = WalkMode::default().get_eye_height(WalkStance::Standing);

  state_on(
    floor(),
    Movement::new(
      MovementCamera::looking_at(Vec3::new(0.0, eye, 0.0), Vec3::new(0.0, eye, 1.0)),
      MovementMode::Walk,
      MovementModes::default(),
    ),
  )
}

fn state_on(physics: PhysicsWorld, movement: Movement) -> GameState {
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  for index in 0..STALKERS {
    objects.create(
      record(
        format!("stalker_{index}"),
        ClsId::AiStlS,
        Vec3::new(0.0, 0.0, f32::from(index) * 20.0),
        index,
      ),
      Some(LEVEL),
    );
  }

  let player: Option<ObjectId> = objects.create(
    record(
      String::from("actor"),
      ClsId::SActor,
      Vec3::new(-500.0, 0.0, -500.0),
      STALKERS,
    ),
    Some(SPAWN_LEVEL),
  );

  assert_eq!(player, Some(player_id()));

  let mut state: GameState = GameState {
    progress: GameProgress {
      seed: 7,
      time: GameTime::new(GameClock::default()),
      objects,
      alife: Alife::new(AlifeSettings::default(), AlifeData::default()),
      player: player_id(),
    },
    level: GameLevelState {
      physics,
      graph_level: Some(LEVEL),
    },
    movement,
    hooks: AlifeHooks::of_defaults().expect("A-Life's hooks"),
  };

  assert!(state.teleport_player(), "the player's record");

  state
}

/// What a shot of `kind` on `zaton` shows, the game standing at tick 597 and the renderer having reported no frame, as
/// the context reads it: every field set or, where nothing is known, null.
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

/// A screenshot job of `kind` filed at `place` on `zaton` at 14:03:22 on 30 November 2026, asked now, its frame sent
/// on the sender answered and its answer on the receiver answered.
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

/// 14:03:22 on 30 November 2026, as the machine's clock shows it.
pub(crate) const SCREENSHOT_TIME: GameScreenshotTime = GameScreenshotTime {
  year: 2026,
  month: 11,
  day: 30,
  hour: 14,
  minute: 3,
  second: 22,
};

/// A screenshot job with the ends a test drives it by: where its frame is sent, and where it is answered.
pub(crate) struct GameScreenshotJobFixture {
  /// The job, for the writer.
  pub job: GameScreenshotJob,
  /// Where the test answers the job's frame, as the renderer would.
  pub frame: Sender<XrfResult<RenderCapture>>,
  /// Where the writer answers the job.
  pub answer: Receiver<GameScreenshotAnswer>,
}

/// What a console line asked of play as a screenshot: its kind and where it is filed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct GameScreenshotAskedFixture {
  /// What the picture holds.
  pub kind: GameScreenshotKind,
  /// Where it is filed.
  pub place: GameScreenshotPlace,
}

/// A screenshot of `kind` the writer saved on `zaton`, 3840 by 2160 pixels.
pub(crate) fn screenshot_saved(kind: GameScreenshotKind) -> GameScreenshotSaved {
  GameScreenshotSaved {
    path: PathBuf::from("screenshots").join("ss_2026-11-30_14-03-22_(zaton).png"),
    width_px: 3840,
    height_px: 2160,
    size_bytes: 14_123_456,
    metadata: serde_json::to_value(screenshot_metadata(kind)).expect("the metadata as JSON"),
  }
}

/// A frame `width` by `height` read back, each pixel's red its column and green its row, as the renderer answers it.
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

/// A folder of its own under the system's temporary one for the test `name`, emptied first.
pub(crate) fn temporary_folder(name: &str) -> PathBuf {
  let folder: PathBuf = std::env::temp_dir().join(format!("xrf-game-{name}-{}", std::process::id()));
  let _ = fs::remove_dir_all(&folder);

  folder
}

/// Polls `answer` until the writer answers, failing past `wait`.
pub(crate) fn wait_screenshot(answer: &Receiver<GameScreenshotAnswer>, wait: Duration) -> GameScreenshotAnswer {
  answer.recv_timeout(wait).expect("the writer answers within its wait")
}

/// A world holding a floor at `y = 0`, 400 m across, its two faces wound as X-Ray winds them: clockwise from above.
fn floor() -> PhysicsWorld {
  let corner = |x: f32, z: f32| Vector3d { x, y: 0.0, z };
  let face = |vertices: [u32; 3]| LevelCformFace {
    vertices,
    material: 0,
    is_shadow_suppressed: false,
    is_wallmark_suppressed: false,
    sector: 0,
  };
  let geometry: LevelCformGeometry = LevelCformGeometry::new(
    vec![
      corner(-200.0, -200.0),
      corner(-200.0, 200.0),
      corner(200.0, 200.0),
      corner(200.0, -200.0),
    ],
    vec![face([0, 2, 1]), face([0, 3, 2])],
  )
  .expect("a floor");
  let materials: GameMtlFile = GameMtlFile::new(Vec::new(), Vec::new());

  PhysicsWorld::with_level(&PhysicsLevel::of_cform(&geometry, &materials).expect("the floor")).expect("a world")
}
