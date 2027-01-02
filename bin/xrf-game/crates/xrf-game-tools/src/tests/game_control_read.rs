use std::cell::Cell;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use xrf_audio::{AudioGains, AudioSceneReport};
use xrf_collections::BTreeSet;
use xrf_engine_target::XrayEngine;
use xrf_environment::{EnvironmentSection, WeatherDescriptor, WeatherKeyframe};
use xrf_error::XrfResult;
use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};
use xrf_game_command::CommandKind;
use xrf_game_console::Pending;
use xrf_game_contract::MovementHeading;
use xrf_game_devtools::DevtoolsPanelKind;
use xrf_game_loop::{GameLoop, LoopClock, LoopPace, LoopPauseReason, LoopSession, LoopStatus, LoopStepper};
use xrf_game_movement::{FlyMode, MovementCamera};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_overlay::OverlayBuildTimes;
use xrf_game_presentation::{
  GameCameraManager, GameFrameTimes, GameFreeFlight, GameHudPart, GameMainLap, GameMainPart, GameMainTimes,
  GameMainWindow, GameMemoryView, GameScreenshotKind, GameSoundHeard, GameSoundReading, GameSoundServer, GameSoundView,
  GameViewTarget, GameWeatherReportReading,
};
use xrf_game_server::fixtures::fixture_damage_history::damage_history;
use xrf_game_server::fixtures::fixture_effect_history::effect_history;
use xrf_game_server::{GameAlifeRead, GameEventHistories, GameMovementReading, GameObjectReference, GameServerLine};
use xrf_game_settings::{GameLoadedSettings, GameSettingsStore};
use xrf_game_state::fixtures::combat_fixtures::armed_state;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{
  CommandCount, LEVEL, latest_frame, record, start_loop, state, static_data_mut,
};
use xrf_game_state::{GamePauseReason, GameState};
use xrf_math::glam::Vec3;
use xrf_process::ProcessMemory;
use xrf_renderer_contract::{
  RenderBackend, RenderDeviceReport, RenderDlssAvailability, RenderDrawableKind, RenderDrawableReport,
  RenderFrameReport, RenderGraphPass, RenderGraphPassKind, RenderGraphReport, RenderGraphTransient, RenderGroupCost,
  RenderMemoryReport, RenderMemorySection, RenderPassCost, RenderSceneId,
};
use xrf_world::{
  WorldAmbientEffectReport, WorldAmbientReport, WorldMusicCommand, WorldSceneSound, WorldSoundAcousticsReport,
  WorldSoundChannelReport, WorldSoundKind, WorldSoundMusicReport, WorldSoundReport, WorldSoundVoiceReport,
  WorldWeatherEffectReport, WorldWeatherReport,
};

use crate::control::read::declared::game_control_sound_read::GameControlSoundRead;
use crate::control::read::game_read_line::GameReadLine;
use crate::control::read::game_read_reply::GameReadReply;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panels::GamePanels;
use crate::devtools::game_readout_lines::GameReadoutLines;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::read::game_frame_section::GameFrameSection;
use crate::read::presentation_status::game_presentation_status::GamePresentationStatus;
use crate::read::presentation_status::game_presentation_status_game::GamePresentationStatusGame;
use crate::read::presentation_status::game_presentation_status_tools::GamePresentationStatusTools;
use crate::read::presentation_status::game_presentation_status_view::GamePresentationStatusView;
use crate::read::status::game_memory_reading::GameMemoryReading;
use crate::read::status::game_status_measured::GameStatusMeasured;
use crate::read::status::game_status_reading::GameStatusReading;
use crate::read::status::game_status_shown::GameStatusShown;
use crate::screenshot::game_screenshot_metadata::GameScreenshotMetadata;
use crate::tests::fixtures::{ReadsFixture, StubView, create_lent, presentation_status, presentation_status_game};
use crate::timing::game_tick_times::GameTickTimes;

const WAIT: Duration = Duration::from_secs(5);

fn show(presentation_status: GamePresentationStatus) -> GameStatusShown {
  GameStatusShown {
    presentation_status,
    measured: GameStatusMeasured::default(),
  }
}

fn show_nothing() -> GameStatusShown {
  show(presentation_status(Some(presentation_status_game())))
}

fn show_view_target(view_target: GameViewTarget, at: Instant) -> GameStatusShown {
  let mut shown: GameStatusShown = show_nothing();

  shown.presentation_status.at = at;
  shown.presentation_status.view.view_target = view_target;
  shown
}

fn show_everything_known(camera_manager: &GameCameraManager) -> GameStatusShown {
  let mut shown: GameStatusShown = show_view_target(camera_manager.get_view_target(), Instant::now());

  shown.presentation_status.game = Some(GamePresentationStatusGame {
    sim_state: LoopPace::Stepping {
      until: 4300,
      holds: vec![GamePauseReason::DEVELOPER],
    },
    latest: Some(Arc::new(latest_frame(4210))),
    record_path: Some(PathBuf::from("session.jsonl")),
    ..presentation_status_game()
  });
  shown.presentation_status.tools = GamePresentationStatusTools {
    is_on: true,
    panels: BTreeSet::from([DevtoolsPanelKind::Inspector]),
    inspected: ObjectId::of_raw(3),
    is_drawer_open: true,
  };
  shown
}

fn show_ticks(game: &GameLoop<GameState>) -> GameStatusShown {
  GameStatusShown {
    measured: GameStatusMeasured {
      tick_times: Some(GameTickTimes::read(game)),
      ..GameStatusMeasured::default()
    },
    ..show_nothing()
  }
}

fn time_the_main_thread() -> GameMainTimes {
  let mut times: GameMainTimes = GameMainTimes::default();
  let long_ago: Instant = Instant::now()
    .checked_sub(GameMainWindow::LENGTH * 2)
    .expect("a clock this far on");

  times.record_iteration(&GameMainLap::begin(long_ago));

  let mut lap: GameMainLap = GameMainLap::begin(Instant::now());

  lap.end_wait();

  for part in GameMainPart::ALL {
    lap.end(part);
  }

  times.record_iteration(&lap);
  times.record_build(Instant::now(), Duration::from_micros(40), OverlayBuildTimes::default());
  times
}

fn wait_for_a_window(game: &GameLoop<GameState>) {
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_snapshots().get_timings().window.is_none() {
    assert!(Instant::now() < deadline, "no second of ticks ended");
    std::thread::sleep(Duration::from_millis(20));
  }
}

struct Lending {
  store: GameSettingsStore,
  frame_times: Mutex<GameFrameTimes>,
}

impl Lending {
  fn new() -> Self {
    Self {
      store: GameSettingsStore::new(GameLoadedSettings::default(), Vec::new()),
      frame_times: Mutex::new(GameFrameTimes::default()),
    }
  }

  fn lend<'a>(&'a self, game_loop: Option<&'a GameLoop<GameState>>) -> GamePanelContext<'a> {
    GamePanelContext {
      game_loop,
      ..create_lent(&self.store, &self.frame_times)
    }
  }
}

fn answer(reply: GameReadReply) -> Result<Value, String> {
  let mut pending: Pending<Result<Value, String>> = match reply {
    GameReadReply::Now(answer) => return answer,
    GameReadReply::Later(pending) => pending,
  };
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(answer) = pending.try_take(Instant::now()) {
      return answer.and_then(|answer| answer);
    }

    assert!(Instant::now() < deadline, "the loop never answered");
    std::thread::sleep(Duration::from_millis(1));
  }
}

fn read_status(game: &GameLoop<GameState>, shown: &GameStatusShown) -> Value {
  let lending: Lending = Lending::new();

  answer(ReadsFixture::default().read("status", json!({}), &lending.lend(Some(game)), || shown.clone()))
    .expect("a status")
}

fn never_shown() -> GameStatusShown {
  panic!("a read other than the status assembled the status's presentation")
}

struct PlayingView {
  voices: Vec<WorldSoundVoiceReport>,
}

impl GameSoundView for PlayingView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    Some(WorldSceneSound {
      scene: RenderSceneId(1),
      report: WorldSoundReport {
        is_audible: true,
        voices: self.voices.clone(),
        ..WorldSoundReport::default()
      },
    })
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}

#[derive(Default)]
struct CountingServer {
  asked: Cell<u32>,
}

impl GameSoundServer for CountingServer {
  fn describe_scene(&self, _: u32) -> XrfResult<Option<AudioSceneReport>> {
    self.asked.set(self.asked.get() + 1);

    Ok(None)
  }
}

fn voice(id: u64) -> WorldSoundVoiceReport {
  WorldSoundVoiceReport {
    id,
    sound: format!("sound_{id}"),
    kind: WorldSoundKind::Static,
    category: WorldSoundKind::Static.get_category(),
    object: None,
    position: [0.0; 3],
    is_2d: false,
    distance: Some(10.0),
    gain: Some(id as f32 / 1000.0),
    occlusion: None,
    transmission: None,
    reverb_send: None,
    is_binaural: false,
    is_real: false,
    is_loading: false,
    restarts: 0,
  }
}

fn list_keys(value: &Value) -> Vec<String> {
  value
    .as_object()
    .map(|object| object.keys().cloned().collect())
    .unwrap_or_default()
}

fn collect_number_names(object: &Map<String, Value>, names: &mut Vec<String>) {
  for (name, value) in object {
    match value {
      Value::Number(_) => names.push(name.clone()),
      Value::Array(items) if items.iter().all(Value::is_number) && !items.is_empty() => names.push(name.clone()),
      Value::Object(inner) => collect_number_names(inner, names),
      Value::Array(items) => {
        for item in items.iter().filter_map(Value::as_object) {
          collect_number_names(item, names);
        }
      }
      _ => {}
    }
  }
}

fn find_unitless(reading: &Value) -> Vec<String> {
  const UNITS: [&str; 10] = ["Us", "Ms", "M", "S", "Deg", "Bytes", "Px", "PerS", "PerSecond", "Kg"];
  // A memory entity's `bytes` is a unit by itself.
  const BARE_UNITS: [&str; 1] = ["bytes"];
  // Counts, indexes and ids by name.
  const REPORT_COUNTS: [&str; 33] = [
    "frames",
    "used",
    "capacity",
    "drawn",
    "excess",
    "inView",
    "shadowed",
    "volumetric",
    "fullClusters",
    "commands",
    "keptClusters",
    "keptTriangles",
    "occludedClusters",
    "occludedTriangles",
    "movableObjects",
    "effects",
    "particles",
    "simulated",
    "renderPass",
    "ordinal",
    "first",
    "last",
    "modifiers",
    "played",
    "restarts",
    "triangles",
    "realVoices",
    "targets",
    "unlistedVoices",
    "gpuCount",
    "renderThreadCount",
    "swapchainCount",
    "otherCount",
  ];
  // Linear gains, and shares from 0 to 1.
  const RATIOS: [&str; 11] = [
    "weight",
    "gain",
    "occlusion",
    "transmission",
    "reverbSend",
    "mixerLoad",
    "master",
    "music",
    "ambience",
    "world",
    "previews",
  ];
  const COUNTS_AND_IDS: [&str; 27] = [
    "moreMatched",
    "dropped",
    "restores",
    "tick",
    "id",
    "seed",
    "slot",
    "generation",
    "objects",
    "online",
    "squads",
    "members",
    "switchSwept",
    "switchWentOnline",
    "switchWentOffline",
    "scheduleUpdated",
    "count",
    "gameVertex",
    "levelVertex",
    "rank",
    "reputation",
    "money",
    "rounds",
    "magazineRounds",
    "ammoType",
    "activeSlot",
    "forward",
  ];
  let mut names: Vec<String> = Vec::new();

  collect_number_names(reading.as_object().expect("an object"), &mut names);
  names.retain(|name| {
    let is_unit: bool = UNITS.iter().any(|unit| name.ends_with(unit)) || BARE_UNITS.contains(&name.as_str());
    let is_counted: bool = COUNTS_AND_IDS.contains(&name.as_str())
      || REPORT_COUNTS.contains(&name.as_str())
      || RATIOS.contains(&name.as_str())
      || name.ends_with("Count")
      || name.ends_with("Id")
      || name.ends_with("Tick")
      || name.ends_with("Ticks");

    !is_unit && !is_counted
  });
  names
}

#[test]
fn answers_the_status_read_with_the_level_tick_and_camera() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let status: Value = read_status(&game, &show_nothing());

  assert_eq!(status["level"], "shore");
  assert!(status["tick"].is_u64());
  assert_eq!(status["timeOfDay"].as_str().map(str::len), Some(5), "{status}");
  assert_eq!(status["camera"]["positionM"], json!([0.0, 0.0, 0.0]));
  assert_eq!(status["camera"]["forward"], json!([0.0, 0.0, 1.0]));
  assert_eq!(status["camera"]["headingDeg"], 0.0);
  assert_eq!(status["alife"]["objects"], 51);
  assert!(status["alife"]["untilUpdateMs"].is_u64());
  assert_eq!(status["isReplaying"], false);
  assert_eq!(status["view"], "actor");
  assert!(status["freeCamera"].is_null(), "{status}");
  assert_eq!(status["windowInput"], "on");
}

#[test]
fn answers_the_status_read_with_the_sim_state_running_paused_by_each_reason_and_stepping_to_its_tick() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let menu: LoopPauseReason = LoopPauseReason::new("menu");
  let read_sim_state = |sim_state: LoopPace| {
    let mut shown: GameStatusShown = show_nothing();

    shown.presentation_status.game.as_mut().expect("a game").sim_state = sim_state;
    read_status(&game, &shown)["simState"].clone()
  };

  assert_eq!(
    read_sim_state(LoopPace::Running),
    json!({ "kind": "running", "pauseReasons": [], "untilTick": null })
  );

  for holds in [
    vec![GamePauseReason::DEVELOPER],
    vec![menu],
    vec![GamePauseReason::DEVELOPER, menu],
  ] {
    let names: Vec<&str> = holds.iter().map(LoopPauseReason::get_name).collect();

    assert_eq!(
      read_sim_state(LoopPace::Paused { tick: 597, holds }),
      json!({ "kind": "paused", "pauseReasons": names, "untilTick": null }),
      "each pause reason named, in the order taken"
    );
  }

  assert_eq!(
    read_sim_state(LoopPace::Stepping {
      until: 4300,
      holds: vec![GamePauseReason::DEVELOPER],
    }),
    json!({ "kind": "stepping", "pauseReasons": ["developer"], "untilTick": 4300 })
  );
}

#[test]
fn answers_the_status_read_with_the_sim_state_the_loop_published_running_paused_and_stepping() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let read_with_sim_state = || {
    let mut shown: GameStatusShown = show_nothing();

    shown.presentation_status.game.as_mut().expect("a game").sim_state = game.get_snapshots().get_pace();
    read_status(&game, &shown)["simState"].clone()
  };

  assert_eq!(read_with_sim_state()["kind"], "running");

  game
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  assert_eq!(
    read_with_sim_state(),
    json!({ "kind": "paused", "pauseReasons": ["developer"], "untilTick": null })
  );

  // Ten seconds of ticks, so the read meets the step still running.
  let until: u64 = game
    .step(GamePauseReason::DEVELOPER, 1_000)
    .recv_timeout(WAIT)
    .expect("the loop takes the step")
    .until;

  assert_eq!(
    read_with_sim_state(),
    json!({ "kind": "stepping", "pauseReasons": ["developer"], "untilTick": until })
  );
}

#[test]
fn answers_the_status_read_with_the_seed_cycle_game_time_tools_and_recording_as_presentation_holds_them() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let status: Value = read_status(&game, &show_everything_known(&GameCameraManager::default()));

  assert_eq!(status["seed"], 7);
  assert_eq!(status["weatherCycle"], "w_clear1");
  assert_eq!(status["gameElapsedMs"], 42_100, "the latest frame's");
  assert_eq!(
    status["tools"],
    json!({ "isOn": true, "panels": ["inspector"], "inspectedId": 3, "isDrawerOpen": true })
  );
  assert_eq!(
    status["recording"],
    json!({ "recordPath": "session.jsonl", "replayPath": null })
  );
  assert_eq!(status["isReplaying"], false, "kept where it was read before");
}

#[test]
fn assembles_the_status_reads_presentation_for_a_status_read_alone() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let lending: Lending = Lending::new();
  let assembled: Cell<u32> = Cell::new(0);
  let show = || {
    assembled.set(assembled.get() + 1);
    show_nothing()
  };
  let mut read: ReadsFixture = ReadsFixture::default();

  for (name, values) in [
    ("alife", json!({ "rows": 1 })),
    ("events", json!({})),
    ("find", json!({ "text": "stalker" })),
    ("object", json!({ "object": "1" })),
    ("relation", json!({ "object": "1" })),
    ("paths", json!({})),
    ("falls", json!({})),
    ("effects", json!({})),
    ("effect_events", json!({})),
    ("damage_events", json!({})),
    ("damage_table", json!({})),
    ("navigation", json!({})),
    ("quests", json!({})),
    ("state_machines", json!({})),
    ("state_machine", json!({ "name": "jup.door" })),
    ("frame", json!({})),
    ("weather", json!({})),
    ("sound", json!({})),
  ] {
    // The answer does not matter, only whether the read called `show`.
    let _answered: Result<Value, String> = answer(read.read(name, values, &lending.lend(Some(&game)), show));
  }

  assert_eq!(assembled.get(), 0, "no other read assembles it");

  answer(read.read("status", json!({}), &lending.lend(Some(&game)), show)).expect("a status");

  assert_eq!(assembled.get(), 1, "a status read assembles it once");
}

fn stand_everything() -> GamePresentationStatus {
  let camera: MovementCamera = MovementCamera::facing(Vec3::new(1.0, 2.0, 3.0), MovementHeading::default());
  let mut presentation: GamePresentationStatus = presentation_status(Some(GamePresentationStatusGame {
    sim_state: LoopPace::Paused {
      tick: 4210,
      holds: vec![GamePauseReason::DEVELOPER],
    },
    latest: Some(Arc::new(latest_frame(4210))),
    record_path: Some(PathBuf::from("session.jsonl")),
    ..presentation_status_game()
  }));

  presentation.view = GamePresentationStatusView {
    view_target: GameViewTarget::FreeCamera(GameFreeFlight::new(camera, presentation.at)),
    camera: Some(camera),
    drawn: BTreeSet::from([GameDrawKind::Squads]),
    hud_hidden: BTreeSet::from([GameHudPart::Weapon]),
    debug_view: GameDebugView::Albedo,
    gpu_losses: 0,
  };
  presentation.tools = GamePresentationStatusTools {
    is_on: true,
    panels: BTreeSet::from([DevtoolsPanelKind::Weather, DevtoolsPanelKind::Inspector]),
    inspected: ObjectId::of_raw(3),
    is_drawer_open: true,
  };
  presentation.is_window_input = false;
  presentation
}

/// The status read takes its tick, day and actor camera from the loop, so they are not compared.
#[test]
fn renders_one_presentation_status_alike_in_the_status_read_a_captures_metadata_and_the_readout() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let presentation: GamePresentationStatus = stand_everything();
  let status: Value = read_status(&game, &show(presentation.clone()));
  let metadata: Value = serde_json::to_value(GameScreenshotMetadata::of(
    &presentation,
    None,
    GameScreenshotKind::Tools,
  ))
  .expect("the metadata as JSON");
  let frame: Vec<String> = GameReadoutLines::create_frame_lines(&presentation);
  let camera: Vec<String> = GameReadoutLines::create_camera_lines(&presentation);

  for field in [
    "level",
    "seed",
    "weatherCycle",
    "gameElapsedMs",
    "isReplaying",
    "view",
    "drawn",
    "hudHidden",
    "debugView",
  ] {
    assert_eq!(status[field], metadata[field], "{field}");
    assert!(!status[field].is_null(), "{field} known");
  }

  assert_eq!(status["simState"]["kind"], "paused");
  assert_eq!(metadata["isPaused"], true);
  assert_eq!(metadata["tick"], 4210);
  assert_eq!(frame[0], "Tick 4210 · paused");

  assert_eq!(
    frame[1],
    format!(
      "{} · {}",
      metadata["timeOfDay"].as_str().expect("a time"),
      metadata["weatherCycle"].as_str().expect("a cycle")
    )
  );
  assert_eq!(metadata["debugView"], "albedo");
  assert_eq!(frame[2], "Debug view: Albedo");

  assert_eq!(metadata["camera"]["positionM"], json!([1.0, 2.0, 3.0]));
  assert_eq!(status["freeCamera"]["positionM"], metadata["camera"]["positionM"]);
  assert_eq!(camera[1], "x 1.0 y 2.0 z 3.0");
  assert_eq!(
    camera[0],
    format!(
      "Free camera · {} m/s",
      status["freeCamera"]["speedMPerS"].as_f64().expect("a speed") as f32
    )
  );

  assert_eq!(status["windowInput"], "off");
  assert_eq!(
    status["tools"],
    json!({ "isOn": true, "panels": ["inspector", "weather"], "inspectedId": 3, "isDrawerOpen": true })
  );
  assert_eq!(status["recording"]["recordPath"], "session.jsonl");
}

#[test]
fn says_a_tools_shot_shows_the_developer_layer_only_in_a_development_run() {
  let shown = |is_development: bool, kind: GameScreenshotKind| -> (bool, bool) {
    let mut presentation: GamePresentationStatus = stand_everything();

    presentation.is_development = is_development;

    let metadata: GameScreenshotMetadata = GameScreenshotMetadata::of(&presentation, None, kind);

    (metadata.is_developer_layer_shown, metadata.is_drawn_shown)
  };

  assert_eq!(shown(true, GameScreenshotKind::Tools), (true, true));
  assert_eq!(
    shown(false, GameScreenshotKind::Tools),
    (false, false),
    "a release run assembles no developer overlay"
  );
  assert_eq!(shown(true, GameScreenshotKind::Clean), (false, false));
  assert_eq!(shown(false, GameScreenshotKind::Clean), (false, false));
}

#[test]
fn stands_the_inspected_object_only_while_the_inspector_shows_it() {
  let mut panels: GamePanels = GamePanels::default();

  assert_eq!(
    GamePresentationStatusTools::of(&panels),
    GamePresentationStatusTools::default()
  );

  panels.inspect(GameObjectReference::parse("3").expect("an id"));
  panels.set_tools(true);
  panels.set_drawer_open(true);

  assert_eq!(
    GamePresentationStatusTools::of(&panels),
    GamePresentationStatusTools {
      is_on: true,
      panels: BTreeSet::from([DevtoolsPanelKind::Inspector]),
      inspected: ObjectId::of_raw(3),
      is_drawer_open: true,
    }
  );

  panels.shut(DevtoolsPanelKind::Inspector);

  assert_eq!(
    GamePresentationStatusTools::of(&panels).inspected,
    None,
    "nothing is inspected while the inspector is shut"
  );
}

#[test]
fn reads_and_renders_where_the_game_stands_sending_a_recorded_session_nothing() {
  let seen: Arc<AtomicUsize> = Arc::default();
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);
  let game: GameLoop<GameState> = GameLoop::start(
    LoopStepper::new(clock.get_step(), state()),
    clock,
    LoopSession {
      observer: Some(Box::new(CommandCount(Arc::clone(&seen)))),
      ..LoopSession::default()
    },
  )
  .expect("the loop starts");
  let mut shown: GameStatusShown = show(stand_everything());

  shown.presentation_status.game.as_mut().expect("a game").sim_state = game.get_snapshots().get_pace();

  let tick: u64 = read_status(&game, &shown)["tick"].as_u64().expect("a tick");
  let _metadata: GameScreenshotMetadata =
    GameScreenshotMetadata::of(&shown.presentation_status, None, GameScreenshotKind::Clean);
  let _lines: Vec<String> = GameReadoutLines::create_frame_lines(&shown.presentation_status)
    .into_iter()
    .chain(GameReadoutLines::create_camera_lines(&shown.presentation_status))
    .collect();
  let deadline: Instant = Instant::now() + WAIT;

  // Run a few ticks, so a command sent by any of it would have been taken.
  while game
    .get_snapshots()
    .get_latest()
    .is_none_or(|latest| latest.tick < tick + 3)
  {
    assert!(Instant::now() < deadline, "the loop stopped ticking");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(seen.load(Ordering::Relaxed), 0, "no command reached the loop");
}

#[test]
fn assembles_the_status_reads_presentation_from_what_is_shown_alone() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let camera_manager: GameCameraManager = GameCameraManager::default();
  let now: Instant = Instant::now();

  camera_manager.stand_free(
    MovementCamera::looking_at(Vec3::new(300.0, 80.0, -40.0), Vec3::new(300.0, 80.0, -39.0)),
    now,
  );

  let mut shown: GameStatusShown = show_view_target(camera_manager.get_view_target(), now);

  shown.presentation_status.is_window_input = false;
  shown.presentation_status.view.drawn = BTreeSet::from([GameDrawKind::Switch, GameDrawKind::Squads]);
  shown.presentation_status.view.hud_hidden = BTreeSet::from([GameHudPart::Weapon, GameHudPart::Crosshair]);
  shown.presentation_status.view.debug_view = GameDebugView::Albedo;
  shown.measured.memory = GameMemoryReading {
    committed_bytes: Some(1_800_000_000),
    working_set_bytes: Some(1_200_000_000),
    ..GameMemoryReading::default()
  };

  let status: Value = read_status(&game, &shown);

  assert_eq!(status["camera"]["positionM"], json!([0.0, 0.0, 0.0]));
  assert_eq!(status["view"], "free");
  assert_eq!(status["freeCamera"]["positionM"], json!([300.0, 80.0, -40.0]));
  assert_eq!(status["freeCamera"]["forward"], json!([0.0, 0.0, 1.0]));
  assert_eq!(status["freeCamera"]["speedMPerS"], FlyMode::default().speed);
  assert_eq!(status["windowInput"], "off");
  assert_eq!(status["drawn"], json!(["squads", "switch"]));
  assert_eq!(status["hudHidden"], json!(["crosshair", "weapon"]));
  assert_eq!(status["debugView"], "albedo");
  assert_eq!(status["memory"]["committedBytes"], 1_800_000_000_u64);
  assert_eq!(status["memory"]["workingSetBytes"], 1_200_000_000_u64);

  let nothing: Value = read_status(&game, &show_nothing());

  assert_eq!(nothing["drawn"], json!([]));
  assert_eq!(nothing["hudHidden"], json!([]));
  assert_eq!(nothing["debugView"], "off");
}

#[test]
fn answers_the_status_read_with_the_loops_tick_times_by_span_in_microseconds() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());

  wait_for_a_window(&game);

  let status: Value = read_status(&game, &show_ticks(&game));
  let ticks: &Value = &status["loop"];
  let names: Vec<&str> = ticks["spans"]
    .as_array()
    .expect("the spans")
    .iter()
    .filter_map(|span| span["name"].as_str())
    .collect();

  assert_eq!(
    names,
    [
      "tick",
      "step",
      "intake",
      "patrol",
      "formation",
      "crowd",
      "give way",
      "attack",
      "decide",
      "path",
      "intent",
      "interact",
      "obstacles",
      "rigid bodies",
      "knockdowns",
      "movement",
      "equip",
      "weapons",
      "projectiles",
      "ballistics",
      "effects",
      "uses",
      "health",
      "knockback",
      "stagger",
      "death",
      "vitals",
      "sound",
      "physics step",
      "game time",
      "alife",
      "read ahead",
      "animation",
      "body",
      "volumes",
      "script update",
      "logic",
      "perceive",
      "publish",
      "frame",
      "models"
    ]
  );
  assert_eq!(ticks["windowTicks"], 100, "a second at the default rate");
  assert_eq!(ticks["tickLengthUs"], 10_000.0);
  assert!(ticks["lateTicks"].is_u64(), "{ticks}");
  assert_eq!(ticks["lateness"]["name"], "lateness");

  for span in ticks["spans"]
    .as_array()
    .expect("the spans")
    .iter()
    .chain([&ticks["lateness"]])
  {
    for figure in ["lastUs", "meanUs", "worstUs"] {
      assert!(span[figure].is_number(), "{figure} of {span}");
    }
  }
}

#[test]
fn answers_the_status_read_with_the_main_threads_times_by_span_in_microseconds_and_how_often_a_second() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let status: Value = read_status(
    &game,
    &GameStatusShown {
      measured: GameStatusMeasured {
        main_times: time_the_main_thread(),
        ..GameStatusMeasured::default()
      },
      ..show_nothing()
    },
  );
  let main: &Value = &status["main"];
  let names = |list: &str| -> Vec<String> {
    main[list]
      .as_array()
      .expect("a list")
      .iter()
      .filter_map(|span| span["name"].as_str().map(String::from))
      .collect()
  };

  assert_eq!(
    names("spans"),
    ["iteration", "events", "flow", "console", "layers update", "draw"]
  );
  assert_eq!(names("builds"), ["build", "game side", "egui run", "tessellation"]);

  // The window lasts two seconds or a little more.
  let wakeups: f64 = main["wakeupsPerS"].as_f64().expect("a rate once a window ended");

  assert!(wakeups > 0.9 && wakeups <= 1.0, "{wakeups}");

  for figure in ["lastUs", "meanUs", "worstUs"] {
    assert!(main["spans"][0][figure].is_number(), "{figure} of {main}");
  }

  // One build has a latest time, but no mean or rate before a second of builds.
  assert_eq!(main["builds"][1]["lastUs"], 40.0, "the game's side as given");
  assert!(
    main["builds"][0]["meanUs"].is_null() && main["buildsPerS"].is_null(),
    "{main}"
  );
}

#[test]
fn reads_the_memory_the_readout_shows_in_bytes_and_null_where_not_read() {
  let report: RenderFrameReport = RenderFrameReport {
    memory: RenderMemoryReport {
      used: Some(3_000_000_000),
      budget: Some(15_000_000_000),
      allocated: Some(2_500_000_000),
      // The count is independent of the sections, which a frame report leaves out.
      resources: Some(1_020),
      ..RenderMemoryReport::default()
    },
    ..RenderFrameReport::default()
  };

  assert_eq!(
    serde_json::to_value(GameMemoryReading::of(
      Some(ProcessMemory {
        committed: 1_800_000_000,
        private_working_set: Some(1_200_000_000),
        ..ProcessMemory::default()
      }),
      Some(&report)
    ))
    .expect("written"),
    json!({
      "committedBytes": 1_800_000_000_u64,
      "workingSetBytes": 1_200_000_000_u64,
      "gpuUsedBytes": 3_000_000_000_u64,
      "gpuBudgetBytes": 15_000_000_000_u64,
      "rendererAllocatedBytes": 2_500_000_000_u64,
      "rendererResources": 1020,
    })
  );
  assert_eq!(
    serde_json::to_value(GameMemoryReading::of(None, None)).expect("written"),
    json!({
      "committedBytes": null,
      "workingSetBytes": null,
      "gpuUsedBytes": null,
      "gpuBudgetBytes": null,
      "rendererAllocatedBytes": null,
      "rendererResources": null,
    }),
    "a figure not read is null, never a zero"
  );

  let committed_alone: Value = serde_json::to_value(GameMemoryReading::of(
    Some(ProcessMemory {
      committed: 1,
      ..ProcessMemory::default()
    }),
    None,
  ))
  .expect("written");

  assert!(
    committed_alone["workingSetBytes"].is_null(),
    "a working set the system does not tell is null beside the commit: {committed_alone}"
  );
}

#[test]
fn answers_an_alife_read_with_as_many_rows_as_asked() {
  let mut crowded: GameState = state();
  let objects: &mut ObjectRegistry = &mut crowded.world.objects;

  // More stalkers near the player than any read lists.
  for index in 0..250 {
    objects
      .create(
        record(format!("crowd_{index}"), "stalker", Vec3::new(1.0, 0.0, 0.0)),
        Some(*LEVEL),
      )
      .expect("a free slot");
  }

  let game: GameLoop<GameState> = start_loop(crowded, LoopSession::default());
  let lending: Lending = Lending::new();
  let mut read: ReadsFixture = ReadsFixture::default();
  let mut alife = |rows: Option<u64>| {
    answer(read.read(
      "alife",
      json!({ "rows": rows }),
      &lending.lend(Some(&game)),
      never_shown,
    ))
    .expect("an A-Life reading")
  };
  let deadline: Instant = Instant::now() + WAIT;

  // Read until A-Life's first update has brought the crowd online.
  while alife(Some(0))["status"]["online"].as_u64().unwrap_or_default() < 250 {
    assert!(Instant::now() < deadline, "the crowd never came online");
    std::thread::sleep(Duration::from_millis(5));
  }

  let count = |reading: &Value| reading["lists"]["objects"].as_array().map(Vec::len);

  assert_eq!(count(&alife(Some(3))), Some(3));
  assert_eq!(count(&alife(None)), Some(50), "the panel's rows unless given");
  assert_eq!(
    count(&alife(Some(GameAlifeRead::MOST_ROWS))),
    Some(200),
    "the bound itself is read"
  );
}

#[test]
fn reads_how_two_objects_regard_each_other_with_what_decides_it() {
  let mut state: GameState = state();

  static_data_mut(&mut state).relations = read_definitions(
    "[relation_scale.faction]\nlevels.enemy.attitude = hostile\nlevels.friend = { from = 1, attitude = friendly }\n\
     [faction.dolg]\nregards.loner = 5\n[faction.loner]\n",
  )
  .relations;

  for (index, name) in [(1, "dolg"), (2, "loner")] {
    let faction = state.static_data.relations.factions.find(name).expect("a faction");

    state
      .world
      .stores
      .factions
      .insert(ObjectId::of_index(index), faction, 0);
  }

  let game: GameLoop<GameState> = start_loop(state, LoopSession::default());
  let lending: Lending = Lending::new();
  let mut read: ReadsFixture = ReadsFixture::default();
  let mut relation = |values: Value| answer(read.read("relation", values, &lending.lend(Some(&game)), never_shown));

  assert_eq!(
    relation(json!({ "object": "1", "other": "2" })),
    Ok(json!({
      "object": { "id": 1, "name": "stalker_1", "faction": "dolg", "species": null },
      "other": { "id": 2, "name": "stalker_2", "faction": "loner", "species": null },
      "toOther": {
        "kind": "faction",
        "value": 5.0,
        "level": "friend",
        "attitude": "friendly",
        "isDefault": false,
        "source": "[faction.dolg] regards.loner"
      },
      "fromOther": {
        "kind": "faction",
        "value": 0.0,
        "level": "enemy",
        "attitude": "hostile",
        "isDefault": true,
        "source": null
      }
    }))
  );

  let to_player: Value = relation(json!({ "object": "1" })).expect("the player without another");

  assert_eq!(to_player["toOther"], Value::Null, "the player has no faction");
  assert!(relation(json!({ "object": "9999" })).is_err());
}

#[test]
fn answers_an_object_read_with_why_there_is_none() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let lending: Lending = Lending::new();
  let mut read: ReadsFixture = ReadsFixture::default();
  let mut object = |object: &str| {
    answer(read.read(
      "object",
      json!({ "object": object }),
      &lending.lend(Some(&game)),
      never_shown,
    ))
  };
  let found: Value = object("1").expect("stalker_1");

  assert_eq!(found["id"], 1);
  assert_eq!(found["name"], "stalker_1");
  assert_eq!(found["positionM"], json!([0.0, 0.0, 20.0]));
  assert_eq!(found["switching"], "byDistance");
  assert_eq!(
    object("9999").err().as_deref(),
    Some("No object 9999: the registry holds none by that id, or let it go")
  );
  assert_eq!(
    object("shore.door").err().as_deref(),
    Some("No object 'shore.door': the registry holds none by that placement key or story id, or let it go")
  );
  assert_eq!(
    ObjectId::of_raw(CommandKind::MOST_WHOLE.unsigned_abs() + 1),
    None,
    "the largest id a read takes is the largest there is"
  );
}

#[test]
fn answers_the_status_read_with_no_game_with_where_play_stands_alone() {
  let lending: Lending = Lending::new();
  let mut shown: GameStatusShown = show(presentation_status(None));

  shown.presentation_status.is_window_input = false;
  shown.presentation_status.is_drawn_hidden = true;
  shown.presentation_status.is_development = false;

  let status: Value = answer(ReadsFixture::default().read("status", json!({}), &lending.lend(None), || shown.clone()))
    .expect("a status with no game");

  assert_eq!(
    status,
    json!({
      "flow": "menu", "menuOpen": true, "windowInput": "off", "background": false, "drawHidden": true,
      "offscreen": false, "development": false
    })
  );

  // A played game holds the same seven fields among the rest.
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let played: Value = read_status(&game, &show_nothing());

  assert_eq!(played["flow"], "playing");
  assert_eq!(played["menuOpen"], false);
  assert_eq!(played["windowInput"], "on");
  assert_eq!(played["background"], false);
  assert_eq!(played["drawHidden"], false);
  assert_eq!(played["offscreen"], false);
  assert_eq!(played["development"], true);
}

#[test]
fn fails_a_read_of_what_no_running_game_holds() {
  let lending: Lending = Lending::new();
  let mut read: ReadsFixture = ReadsFixture::default();
  let mut fail = |name: &str, values: Value| answer(read.read(name, values, &lending.lend(None), show_nothing)).err();

  for (name, values, reason) in [
    ("alife", json!({}), GameReadLine::NO_LOOP),
    ("paths", json!({}), GameReadLine::NO_LOOP),
    ("falls", json!({}), GameReadLine::NO_LOOP),
    ("effects", json!({}), GameReadLine::NO_LOOP),
    ("navigation", json!({}), GameReadLine::NO_LOOP),
    ("quests", json!({}), GameReadLine::NO_LOOP),
    ("state_machines", json!({}), GameReadLine::NO_LOOP),
    ("state_machine", json!({ "name": "jup.door" }), GameReadLine::NO_LOOP),
    ("object", json!({ "object": "1" }), GameReadLine::NO_LOOP),
    ("relation", json!({ "object": "1" }), GameReadLine::NO_LOOP),
    ("find", json!({ "text": "stalker" }), GameReadLine::NO_LOOP),
    ("weather", json!({}), GameServerLine::NO_GAME),
    ("sound", json!({}), GameServerLine::NO_GAME),
    ("events", json!({}), GameServerLine::NO_GAME),
    ("effect_events", json!({}), GameServerLine::NO_GAME),
    ("damage_events", json!({}), GameServerLine::NO_GAME),
    ("damage_table", json!({}), GameReadLine::NO_LOOP),
  ] {
    assert_eq!(fail(name, values).as_deref(), Some(reason), "{name}");
  }
}

#[test]
fn fails_a_loop_read_whose_loop_stopped_before_answering() {
  let mut faulting: GameState = state();

  // A game without its player's record faults at its first step, which ends the loop's thread.
  faulting.world.player = ObjectId::of_index(9_999);

  let game: GameLoop<GameState> = start_loop(faulting, LoopSession::default());
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_snapshots().get_status() == LoopStatus::Running {
    assert!(Instant::now() < deadline, "the loop never stopped");
    std::thread::sleep(Duration::from_millis(1));
  }

  let lending: Lending = Lending::new();

  assert_eq!(
    answer(ReadsFixture::default().read("status", json!({}), &lending.lend(Some(&game)), show_nothing,))
      .err()
      .as_deref(),
    Some(GameReadLine::LOST)
  );
}

#[test]
fn answers_two_sound_reads_within_the_period_with_one_audio_request() {
  let lending: Lending = Lending::new();
  let view: PlayingView = PlayingView { voices: vec![voice(1)] };
  let server: CountingServer = CountingServer::default();
  let mut read: ReadsFixture = ReadsFixture::default();
  let start: Instant = Instant::now();
  let mut sound = |at: Instant| {
    answer(read.read(
      "sound",
      json!({}),
      &GamePanelContext {
        sound_view: &view,
        audio: Some(&server),
        now: at,
        ..lending.lend(None)
      },
      never_shown,
    ))
    .expect("a sound reading")
  };

  assert_eq!(sound(start)["ageMs"], 0);

  let again: Value = sound(start + Duration::from_millis(100));

  assert_eq!(again["ageMs"], 100, "the last read, with its age");
  assert_eq!(again["audioAbsent"], "The audio has not taken scene 1 yet");
  assert_eq!(server.asked.get(), 1, "the audio is asked once within the period");
  assert_eq!(sound(start + Duration::from_millis(250))["ageMs"], 0);
  assert_eq!(server.asked.get(), 2);
}

#[test]
fn lists_the_voices_asked_the_loudest_first() {
  let lending: Lending = Lending::new();
  let view: PlayingView = PlayingView {
    voices: (0..250).map(voice).collect(),
  };
  let server: CountingServer = CountingServer::default();
  let reading: Value = answer(ReadsFixture::default().read(
    "sound",
    json!({ "voices": GameControlSoundRead::MOST_VOICES }),
    &GamePanelContext {
      sound_view: &view,
      audio: Some(&server),
      ..lending.lend(None)
    },
    never_shown,
  ))
  .expect("a sound reading");

  assert_eq!(reading["report"]["voices"].as_array().map(Vec::len), Some(200));
  assert_eq!(
    reading["report"]["voices"][0]["sound"], "sound_249",
    "the loudest first"
  );
  assert_eq!(reading["unlistedVoices"], 50);
}

fn read_frame(
  report: Option<RenderFrameReport>,
  process: Option<ProcessMemory>,
  sections: Option<Vec<GameFrameSection>>,
  seconds: Option<f32>,
) -> Value {
  let lending: Lending = Lending::new();

  if let Some(report) = &report {
    lending.frame_times.lock().expect("the times").push(&report.frame_times);
  }

  answer(ReadsFixture::default().read(
    "frame",
    json!({ "sections": sections, "seconds": seconds }),
    &GamePanelContext {
      device: report.as_ref().map(|_| RenderDeviceReport {
        backend: RenderBackend::Vulkan,
        adapter: String::from("a GPU"),
        driver: None,
        has_ray_queries: false,
        dlss: RenderDlssAvailability::Unbuilt,
        ray_reconstruction: RenderDlssAvailability::Unbuilt,
      }),
      frame_report: report.map(Arc::new),
      process_memory: process,
      ..lending.lend(None)
    },
    never_shown,
  ))
  .expect("a frame reading")
}

#[test]
fn answers_a_frame_read_with_the_summary_and_the_sections_asked_the_rest_null() {
  let report: RenderFrameReport = RenderFrameReport {
    frame_times: vec![16.0, 17.0, 40.0],
    cpu_times: vec![4.0, 4.0, 4.0],
    cpu_time: 4.0,
    width: 3840,
    ..RenderFrameReport::default()
  };
  let shown: Value = read_frame(Some(report.clone()), None, None, None);

  assert_eq!(
    shown["sections"],
    json!(["times", "phases", "passes", "sizes", "counts", "memory"])
  );
  assert_eq!(shown["frameTimes"]["frames"], 3);
  assert_eq!(shown["frameTimes"]["medianMs"], 17.0);
  assert_eq!(shown["cpuTimeMs"], 4.0);
  assert_eq!(shown["widthPx"], 3840);
  assert_eq!(shown["adapter"], "a GPU");
  assert_eq!(shown["gpuTimeAbsent"], "the GPU does not time frames here");
  assert_eq!(
    shown["renderLatencyAbsent"],
    "the GPU's clock cannot be placed on the CPU's here"
  );
  assert_eq!(shown["isReflex"], false);
  assert_eq!(
    shown["reflexLatencyAbsent"],
    "NVIDIA Reflex does not pace the frames, or the driver has no whole frame yet"
  );
  assert!(shown.get("cpuTimes").is_none(), "no per-frame list");
  assert!(shown["groups"].is_null() && shown["graph"].is_null(), "{shown}");
  assert!(
    shown["graphAbsent"].is_null(),
    "the graph not asked has no reason: {shown}"
  );

  let asked: Value = read_frame(Some(report), None, Some(vec![GameFrameSection::Groups]), Some(1.0));

  assert!(asked["groups"].is_array());
  assert!(asked["frameTimes"].is_null() && asked["widthPx"].is_null(), "{asked}");
  assert!(
    shown["frameIntervalsMs"].is_null() && shown["frameIntervalsAbsent"].is_null(),
    "intervals only where asked: {shown}"
  );
}

#[test]
fn answers_the_frame_reads_intervals_oldest_first_as_the_times_summary_sums_them() {
  let report: RenderFrameReport = RenderFrameReport {
    frame_times: vec![16.0, 17.0, 40.0],
    ..RenderFrameReport::default()
  };
  let shown: Value = read_frame(
    Some(report),
    None,
    Some(vec![GameFrameSection::Times, GameFrameSection::Intervals]),
    Some(1.0),
  );

  assert_eq!(shown["frameIntervalsMs"], json!([16.0, 17.0, 40.0]));
  assert_eq!(shown["frameTimes"]["frames"], 3);

  let unframed: Value = read_frame(
    Some(RenderFrameReport::default()),
    None,
    Some(vec![GameFrameSection::Intervals]),
    None,
  );

  assert!(unframed["frameIntervalsMs"].is_null(), "{unframed}");
  assert_eq!(
    unframed["frameIntervalsAbsent"],
    "no frame was reported in the seconds asked"
  );
}

#[test]
fn answers_a_frame_read_before_any_frame_with_every_field_null_and_why() {
  let none: Value = read_frame(None, None, None, None);

  assert_eq!(none["reportAbsent"], "no frame reported yet");
  assert!(
    none["framesPerSecond"].is_null() && none["frameTimes"].is_null(),
    "{none}"
  );
}

#[test]
fn answers_the_frame_reads_memory_section_with_the_processs_commit_and_working_set_in_bytes() {
  let read = |sections: Vec<GameFrameSection>| {
    read_frame(
      Some(RenderFrameReport::default()),
      Some(ProcessMemory {
        committed: 4_096,
        private_working_set: Some(2_048),
        ..ProcessMemory::default()
      }),
      Some(sections),
      None,
    )
  };
  let memory: Value = read(vec![GameFrameSection::Memory]);
  let groups: Value = read(vec![GameFrameSection::Groups]);

  assert_eq!(memory["processCommittedBytes"], 4_096);
  assert_eq!(memory["processWorkingSetBytes"], 2_048);
  assert!(groups["processCommittedBytes"].is_null() && groups["processWorkingSetBytes"].is_null());
}

#[test]
fn answers_the_frame_reads_memory_section_with_the_renderers_walk_and_its_totals_where_none_comes() {
  let report: RenderFrameReport = RenderFrameReport {
    memory: RenderMemoryReport {
      allocated: Some(5),
      ..RenderMemoryReport::default()
    },
    ..RenderFrameReport::default()
  };
  let walked: RenderMemoryReport = RenderMemoryReport {
    allocated: Some(6),
    reserved: Some(8),
    sections: vec![RenderMemorySection {
      name: String::from("Texture"),
      bytes: 6,
      count: 2,
    }],
    ..RenderMemoryReport::default()
  };
  let lending: Lending = Lending::new();
  let read = |memory_view: &dyn GameMemoryView, sections: Vec<GameFrameSection>| {
    answer(ReadsFixture::default().read(
      "frame",
      json!({ "sections": sections }),
      &GamePanelContext {
        frame_report: Some(Arc::new(report.clone())),
        memory_view,
        ..lending.lend(None)
      },
      never_shown,
    ))
    .expect("a frame reading")
  };
  let shown: Value = read(&WalkedView(walked), vec![GameFrameSection::Memory]);

  assert_eq!(
    shown["memory"]["allocatedBytes"], 6,
    "the walk's, newer than the report's"
  );
  assert_eq!(shown["memory"]["reservedBytes"], 8);
  assert_eq!(shown["memory"]["sections"][0]["name"], "Texture");

  // The stub view has no GPU, so the report's totals stay, without sections.
  let unwalked: Value = read(&StubView, vec![GameFrameSection::Memory]);

  assert_eq!(unwalked["memory"]["allocatedBytes"], 5);
  assert_eq!(unwalked["memory"]["sections"], json!([]));
}

struct WalkedView(RenderMemoryReport);

impl GameMemoryView for WalkedView {
  fn describe_memory(&self) -> Receiver<Option<RenderMemoryReport>> {
    let (reply, answer) = mpsc::channel();

    // The receiver may be gone.
    let _ = reply.send(Some(self.0.clone()));

    answer
  }
}

#[test]
fn says_a_value_not_known_as_null_and_leaves_no_field_out_of_any_reading() {
  let graphed: RenderFrameReport = RenderFrameReport {
    gpu_time: Some(5.0),
    render_latency: Some(12.0),
    reflex_latency: Some(11.0),
    frame_times: vec![16.0],
    ..RenderFrameReport::default()
  };
  let every: Vec<GameFrameSection> = vec![
    GameFrameSection::Times,
    GameFrameSection::Phases,
    GameFrameSection::Groups,
    GameFrameSection::Passes,
    GameFrameSection::Sizes,
    GameFrameSection::Counts,
    GameFrameSection::Memory,
    GameFrameSection::Graph,
    GameFrameSection::Intervals,
  ];

  // The fields are the same for known and unknown values, and for any requested sections.
  assert_eq!(
    list_keys(&read_frame(
      Some(graphed),
      Some(ProcessMemory {
        committed: 1,
        private_working_set: Some(1),
        ..ProcessMemory::default()
      }),
      Some(every),
      None
    )),
    list_keys(&read_frame(None, None, Some(Vec::new()), None))
  );

  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let camera_manager: GameCameraManager = GameCameraManager::default();

  camera_manager.stand_free(MovementCamera::looking_at(Vec3::ZERO, Vec3::Z), Instant::now());

  let known: GameStatusShown = show_everything_known(&camera_manager);
  let known_status: Value = read_status(&game, &known);
  let unknown: Value = read_status(&game, &show_nothing());

  assert_eq!(list_keys(&known_status), list_keys(&unknown));

  for block in ["simState", "tools", "recording"] {
    assert_eq!(list_keys(&known_status[block]), list_keys(&unknown[block]), "{block}");
  }

  assert!(
    unknown["simState"]["untilTick"].is_null()
      && unknown["tools"]["inspectedId"].is_null()
      && unknown["recording"]["recordPath"].is_null()
      && unknown["recording"]["replayPath"].is_null()
      && unknown["gameElapsedMs"].is_null(),
    "present and null though not known: {unknown}"
  );
  assert!(
    unknown["movement"].is_null() && known_status["movementAbsent"].is_null(),
    "the movement is read from the latest frame alone"
  );
  assert_eq!(unknown["movementAbsent"], GameStatusReading::NO_FRAME);
  assert_eq!(
    known_status["movement"]["held"],
    json!([]),
    "a list is present though empty"
  );
  assert!(
    known_status["movement"]["stance"].is_null()
      && known_status["movement"]["isOnGround"].is_null()
      && known_status["movement"]["speedMPerS"].is_null(),
    "present and null in flight and with one frame: {known_status}"
  );
  assert_eq!(known_status["movement"]["speedAbsent"], GameMovementReading::ONE_FRAME);
  assert_eq!(
    unknown["simState"]["pauseReasons"],
    json!([]),
    "a list is present though empty"
  );
  assert_eq!(unknown["tools"]["panels"], json!([]), "a list is present though empty");

  let mut uncycled: GameStatusShown = show_nothing();

  if let Some(game) = &mut uncycled.presentation_status.game {
    game.weather_cycle = None;
  }

  assert!(read_status(&game, &uncycled)["weatherCycle"].is_null());

  // The tick times hold the same fields before a tick is timed and after a second of ticks.
  let unread: Value = read_status(&game, &show_nothing());

  wait_for_a_window(&game);

  let ticked: Value = read_status(&game, &show_ticks(&game));

  assert_eq!(list_keys(&unread["loop"]), list_keys(&ticked["loop"]));
  assert_eq!(
    list_keys(&unread["loop"]["lateness"]),
    list_keys(&ticked["loop"]["lateness"])
  );
  assert_eq!(unread["loop"]["spans"], json!([]), "a list is present though empty");
  assert!(unread["loop"]["windowTicks"].is_null() && unread["loop"]["lateTicks"].is_null());
  assert_eq!(
    list_keys(&ticked["loop"]["spans"][0]),
    list_keys(&ticked["loop"]["lateness"])
  );

  // The main thread times list every span before any is timed and after a second.
  let timed: Value = read_status(
    &game,
    &GameStatusShown {
      measured: GameStatusMeasured {
        main_times: time_the_main_thread(),
        ..GameStatusMeasured::default()
      },
      ..show_nothing()
    },
  );

  assert_eq!(list_keys(&unread["main"]), list_keys(&timed["main"]));
  assert_eq!(
    list_keys(&unread["main"]["spans"][0]),
    list_keys(&timed["main"]["spans"][0])
  );
  assert_eq!(
    unread["main"]["spans"].as_array().map(Vec::len),
    Some(6),
    "listed though untimed"
  );
  assert_eq!(
    unread["main"]["builds"].as_array().map(Vec::len),
    Some(4),
    "listed though untimed"
  );
  assert!(unread["main"]["wakeupsPerS"].is_null() && unread["main"]["buildsPerS"].is_null());
  assert!(unread["main"]["spans"][0]["lastUs"].is_null());
  assert!(
    unread["memory"]["workingSetBytes"].is_null(),
    "present and null though not read"
  );

  let lending: Lending = Lending::new();
  let server: CountingServer = CountingServer::default();
  let heard: PlayingView = PlayingView { voices: vec![voice(1)] };
  let sound = |view: &dyn GameSoundView| {
    answer(ReadsFixture::default().read(
      "sound",
      json!({}),
      &GamePanelContext {
        sound_view: view,
        audio: Some(&server),
        ..lending.lend(None)
      },
      never_shown,
    ))
    .expect("a sound reading")
  };

  assert_eq!(list_keys(&sound(&heard)), list_keys(&sound(&StubView)));

  let history: GameEventHistories = told_history();
  let untold: GameEventHistories = GameEventHistories::default();
  let events = |history: &GameEventHistories| {
    answer(ReadsFixture::default().read(
      "events",
      json!({}),
      &GamePanelContext {
        histories: Some(history),
        ..lending.lend(None)
      },
      never_shown,
    ))
    .expect("an events reading")
  };
  let told: Value = events(&history);
  let empty: Value = events(&untold);

  assert_eq!(list_keys(&told), list_keys(&empty));
  assert!(
    empty["oldestTick"].is_null() && empty["newestTick"].is_null(),
    "present and null while nothing was told: {empty}"
  );
  assert_eq!(empty["events"], json!([]), "a list is present though empty");
}

#[test]
fn reads_the_changes_of_effects_on_one_creature_after_a_tick() {
  let histories: GameEventHistories = GameEventHistories {
    effects: effect_history(),
    ..GameEventHistories::default()
  };
  let read = |values: Value| -> Value {
    answer(ReadsFixture::default().read(
      "effect_events",
      values,
      &GamePanelContext {
        histories: Some(&histories),
        ..Lending::new().lend(None)
      },
      never_shown,
    ))
    .expect("a reading of the changes")
  };

  assert_eq!(read(json!({}))["events"].as_array().map(Vec::len), Some(4));

  let one: Value = read(json!({ "creature": 1, "after_tick": 10, "rows": 50 }));

  assert_eq!(one["events"].as_array().map(Vec::len), Some(1), "{one}");
  assert_eq!(one["events"][0]["kind"], "expired");
  assert_eq!(one["events"][0]["itemEntity"], "vodka");
}

#[test]
fn reads_the_hits_on_one_creature_and_what_each_damage_type_would_do_to_it() {
  let histories: GameEventHistories = GameEventHistories {
    damage: damage_history(),
    ..GameEventHistories::default()
  };
  let game: GameLoop<GameState> = start_loop(armed_state(), LoopSession::default());
  let lending: Lending = Lending::new();
  let read = |name: &str, values: Value| -> Value {
    answer(ReadsFixture::default().read(
      name,
      values,
      &GamePanelContext {
        histories: Some(&histories),
        ..lending.lend(Some(&game))
      },
      never_shown,
    ))
    .expect("a reading")
  };
  let hits: Value = read("damage_events", json!({ "creature": 1, "after_tick": 10 }));

  assert_eq!(hits["events"].as_array().map(Vec::len), Some(1), "{hits}");
  assert_eq!(hits["events"][0]["steps"][0]["itemEntity"], "vest");

  let table: Value = read("damage_table", json!({ "power": 0.5 }));

  assert_eq!(table["power"], 0.5);
  assert!(
    table["rows"].as_array().is_some_and(|rows| rows
      .iter()
      .any(|row| row["damageType"] == "bullet" && row["hitsToKill"].is_u64())),
    "{table}"
  );
}

fn told_history() -> GameEventHistories {
  let mut history: GameEventHistories = GameEventHistories::default();

  history.alife.keep(
    30,
    AlifeEvent::Switched {
      id: ObjectId::of_index(4),
      direction: AlifeSwitchDirection::Online,
    },
  );
  history
}

#[test]
fn names_the_unit_of_every_number_in_the_games_own_readings_or_counts_it() {
  let game: GameLoop<GameState> = start_loop(state(), LoopSession::default());
  let lending: Lending = Lending::new();
  let camera_manager: GameCameraManager = GameCameraManager::default();

  camera_manager.stand_free(MovementCamera::looking_at(Vec3::ZERO, Vec3::Z), Instant::now());

  wait_for_a_window(&game);

  let mut shown: GameStatusShown = GameStatusShown {
    measured: GameStatusMeasured {
      memory: GameMemoryReading {
        committed_bytes: Some(2),
        working_set_bytes: Some(1),
        ..GameMemoryReading::default()
      },
      tick_times: Some(GameTickTimes::read(&game)),
      main_times: time_the_main_thread(),
    },
    ..show_everything_known(&camera_manager)
  };

  // Two frames, so the movement's speed is a number.
  if let Some(running) = &mut shown.presentation_status.game {
    running.previous = Some(Arc::new(latest_frame(4209)));
  }

  let status: Value = read_status(&game, &shown);
  let object: Value = answer(ReadsFixture::default().read(
    "object",
    json!({ "object": "1" }),
    &lending.lend(Some(&game)),
    never_shown,
  ))
  .expect("stalker_1");

  let found: Value = answer(ReadsFixture::default().read(
    "find",
    json!({ "text": "stalker" }),
    &lending.lend(Some(&game)),
    never_shown,
  ))
  .expect("the field's stalkers");

  let history: GameEventHistories = told_history();
  let events: Value = answer(ReadsFixture::default().read(
    "events",
    json!({}),
    &GamePanelContext {
      histories: Some(&history),
      ..lending.lend(None)
    },
    never_shown,
  ))
  .expect("the history's events");

  // The time factor is a ratio, game seconds per real second.
  assert_eq!(find_unitless(&status), ["timeFactor"]);
  assert!(find_unitless(&events).is_empty(), "{events}");
  assert_eq!(events["events"][0]["objectId"], 4);
  assert_eq!(status["movement"]["speedMPerS"], 0.0, "{status}");
  assert!(find_unitless(&found).is_empty(), "{found}");
  assert_eq!(found["rows"][0]["distanceM"], 0.0);
  assert!(
    find_unitless(&object).iter().all(|name| name == "health"),
    "a creature's health is its record's own scale: {object}"
  );
}

fn report_everything() -> RenderFrameReport {
  RenderFrameReport {
    frame_times: vec![16.0],
    gpu_time: Some(5.0),
    render_latency: Some(20.0),
    reflex_latency: Some(25.0),
    groups: vec![RenderGroupCost {
      name: String::from("level"),
      record: 1.0,
      finish: 0.5,
    }],
    passes: vec![RenderPassCost {
      name: String::from("gbuffer"),
      gpu_time: 2.0,
    }],
    drawables: vec![RenderDrawableReport {
      kind: RenderDrawableKind::Grass,
      drawn: 10,
      capacity: 20,
    }],
    memory: RenderMemoryReport {
      total: Some(8),
      budget: Some(7),
      used: Some(6),
      allocated: Some(5),
      resources: Some(2),
      reserved: Some(4),
      peak_allocated: Some(5),
      sections: vec![RenderMemorySection {
        name: String::from("textures"),
        bytes: 3,
        count: 2,
      }],
      texture_pool: None,
      geometry_pool: None,
    },
    graph: Some(Box::new(RenderGraphReport {
      passes: vec![RenderGraphPass {
        name: String::from("gbuffer"),
        kind: RenderGraphPassKind::Raster,
        group: String::from("level"),
        render_pass: Some(0),
      }],
      transients: vec![RenderGraphTransient {
        label: String::from("depth"),
        is_texture: true,
        ordinal: 0,
        first: 0,
        last: 1,
        bytes: 64,
      }],
      render_pass_count: 1,
      transient_bytes: 64,
      pooled_count: 1,
      pooled_bytes: 64,
      ..RenderGraphReport::default()
    })),
    ..RenderFrameReport::default()
  }
}

fn sound_everything() -> WorldSoundReport {
  WorldSoundReport {
    is_audible: true,
    game_time: 1_000,
    voices: vec![WorldSoundVoiceReport {
      object: Some(3),
      occlusion: Some(0.5),
      transmission: Some([1.0; 3]),
      reverb_send: Some(0.2),
      ..voice(1)
    }],
    music: Some(WorldSoundMusicReport {
      track: Some(String::from("day")),
      position: Duration::from_secs(1),
      length: Duration::from_secs(2),
      wait: Duration::ZERO,
      chosen: None,
      tracks: vec![String::from("day")],
    }),
    channels: vec![WorldSoundChannelReport {
      channel: String::from("birds"),
      wait: Duration::from_secs(3),
    }],
    real_voices: 1,
    targets: 32,
    mixer_load: Some(0.1),
    acoustics: Some(WorldSoundAcousticsReport {
      triangles: Some(100),
      ..WorldSoundAcousticsReport::default()
    }),
    ..WorldSoundReport::default()
  }
}

fn weather_everything() -> WorldWeatherReport {
  let keyframe: WeatherKeyframe = WeatherKeyframe {
    time: None,
    section: EnvironmentSection::new("09:00:00", "weathers\\w_rain1.ltx"),
  };

  WorldWeatherReport {
    time: 9.5 * 3600.0,
    between: [9.0 * 3600.0, 10.0 * 3600.0],
    weight: 0.5,
    effect: Some(WorldWeatherEffectReport {
      name: String::from("fx_rain"),
      remaining: 30.0,
    }),
    modifiers: 2,
    current: Box::new(WeatherDescriptor::new(&keyframe, XrayEngine::Vanilla)),
    ambient: Some(WorldAmbientReport {
      effect: Some(WorldAmbientEffectReport {
        name: String::from("birds"),
        particles: String::from("ambient\\birds"),
        remaining: Duration::from_secs(4),
      }),
      is_indoors: false,
      wait: Duration::from_secs(5),
      played: 1,
    }),
  }
}

#[test]
fn names_the_unit_of_every_number_in_the_frame_weather_and_sound_reports_or_counts_it() {
  let frame: Value = read_frame(
    Some(report_everything()),
    None,
    Some(vec![
      GameFrameSection::Times,
      GameFrameSection::Intervals,
      GameFrameSection::Phases,
      GameFrameSection::Groups,
      GameFrameSection::Passes,
      GameFrameSection::Sizes,
      GameFrameSection::Counts,
      GameFrameSection::Memory,
      GameFrameSection::Graph,
    ]),
    Some(1.0),
  );
  let heard: GameSoundHeard = GameSoundHeard {
    report: Some(sound_everything()),
    gains: Some(AudioGains::default()),
    ..GameSoundHeard::default()
  };
  let sound: Value = serde_json::to_value(GameSoundReading::of(&heard, Duration::ZERO, 10)).expect("JSON");
  let weather_report: WorldWeatherReport = weather_everything();
  let mut weather: Value = serde_json::to_value(GameWeatherReportReading::of(&weather_report)).expect("JSON");

  // The mix keeps the keyframe's own names, which carry no units.
  weather.as_object_mut().expect("an object").remove("current");

  assert!(find_unitless(&frame).is_empty(), "{:?}", find_unitless(&frame));
  assert_eq!(frame["phases"]["updateMs"], 0.0);
  assert_eq!(frame["passes"][0]["gpuTimeMs"], 2.0);
  assert_eq!(frame["memory"]["totalBytes"], 8);
  assert_eq!(frame["memory"]["sections"][0]["bytes"], 3);
  assert_eq!(frame["particles"]["simulationTimeMs"], 0.0);
  assert!(find_unitless(&sound).is_empty(), "{:?}", find_unitless(&sound));
  assert_eq!(sound["report"]["timeOfDayMs"], 1_000);
  assert_eq!(sound["report"]["music"]["lengthMs"], 2_000);
  assert_eq!(sound["report"]["voices"][0]["distanceM"], 10.0);
  assert!(find_unitless(&weather).is_empty(), "{:?}", find_unitless(&weather));
  assert_eq!(weather["timeOfDayS"], 9.5 * 3600.0);
  assert_eq!(weather["ambient"]["waitMs"], 5_000);
}
