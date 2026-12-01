use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use xrf_audio::AudioSceneReport;
use xrf_error::XrfResult;
use xrf_game_console::Pending;
use xrf_game_developer::DeveloperBuildTimes;
use xrf_game_loop::{GameLoop, LoopClock, LoopSession, LoopStatus, LoopStepper};
use xrf_game_mcp::{GameFrameSection, GameReadSubject};
use xrf_game_movement::{FlyMode, MovementCamera};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_settings::{GameSettings, GameSettingsStore};
use xrf_math::glam::Vec3;
use xrf_renderer::{RenderFrameReport, RenderMemoryReport, RenderSceneId};
use xrf_spawn::ClsId;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldSoundKind, WorldSoundReport, WorldSoundVoiceReport};

use crate::console::game_console_state::GameConsoleState;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_read_reply::GameReadReply;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::memory::game_process_memory::GameProcessMemory;
use crate::read::game_memory_reading::GameMemoryReading;
use crate::read::game_status_measured::GameStatusMeasured;
use crate::read::game_status_shown::GameStatusShown;
use crate::render::game_frame_times::GameFrameTimes;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{LEVEL, create_lent, record, state};
use crate::timing::game_main_lap::GameMainLap;
use crate::timing::game_main_part::GameMainPart;
use crate::timing::game_main_times::GameMainTimes;
use crate::timing::game_main_window::GameMainWindow;
use crate::timing::game_tick_times::GameTickTimes;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// A loop stepping `state`.
fn start(state: GameState) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, LoopSession::default()).expect("the loop starts")
}

/// What presentation shows with the view on the actor, the window's input playing, nothing drawn, the normal picture,
/// no memory read, no tick times and nothing timed on the main thread.
fn show_nothing() -> GameStatusShown {
  GameStatusShown::of(
    &GameFollowed::Actor,
    Instant::now(),
    true,
    &BTreeSet::new(),
    GameDebugView::Final,
    GameStatusMeasured::default(),
  )
}

/// What presentation shows as `show_nothing` does, with `game`'s tick times as it last published them.
fn show_ticks(game: &GameLoop<GameState>) -> GameStatusShown {
  GameStatusShown {
    measured: GameStatusMeasured {
      tick_times: Some(GameTickTimes::read(game)),
      ..GameStatusMeasured::default()
    },
    ..show_nothing()
  }
}

/// Main-thread times over a whole window of iterations, with one build: an iteration ended two seconds ago, read no
/// clock since it began, then one now with its every part.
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
  times.record_build(
    Instant::now(),
    Duration::from_micros(40),
    DeveloperBuildTimes::default(),
  );
  times
}

/// Waits until `game` ended its first second of ticks, so every tick time is known.
fn wait_for_a_window(game: &GameLoop<GameState>) {
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_feed().get_timings().window.is_none() {
    assert!(Instant::now() < deadline, "no second of ticks ended");
    std::thread::sleep(Duration::from_millis(20));
  }
}

/// What the settings and frame times a read's lend borrows hold.
struct Lending {
  /// The settings.
  store: GameSettingsStore,
  /// The frame times.
  frame_times: Mutex<GameFrameTimes>,
}

impl Lending {
  fn new() -> Self {
    Self {
      store: GameSettingsStore::new(GameSettings::default(), Vec::new()),
      frame_times: Mutex::new(GameFrameTimes::default()),
    }
  }

  /// What a build lends with `game_loop` running or none.
  fn lend<'a>(&'a self, game_loop: Option<&'a GameLoop<GameState>>) -> GamePanelLent<'a> {
    GamePanelLent {
      game_loop,
      ..create_lent(&self.store, &self.frame_times)
    }
  }
}

/// `reply`'s answer, polled until the loop answers a read asked of it.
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

/// The status read of `game` with `shown`.
fn read_status(game: &GameLoop<GameState>, shown: &GameStatusShown) -> Value {
  let lending: Lending = Lending::new();

  answer(GameControlRead::default().read(GameReadSubject::Status, &lending.lend(Some(game)), shown, "zaton"))
    .expect("a status")
}

/// A view showing scene 1, heard, playing `voices`.
struct PlayingView {
  /// The voices it plays.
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

/// An audio that has not taken any scene, counting how often it is asked.
#[derive(Default)]
struct CountingServer {
  /// How often it was asked.
  asked: Cell<u32>,
}

impl GameSoundServer for CountingServer {
  fn describe_scene(&self, _: u32) -> XrfResult<Option<AudioSceneReport>> {
    self.asked.set(self.asked.get() + 1);

    Ok(None)
  }
}

/// A static voice `id`, heard at a gain growing with its id, 10 m off.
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

/// The names of `value`'s fields, an object's.
fn list_keys(value: &Value) -> Vec<String> {
  value
    .as_object()
    .map(|object| object.keys().cloned().collect())
    .unwrap_or_default()
}

/// Every number-holding field among `object`'s and its nested objects', by its name, an array of numbers counted once.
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

/// The number-holding fields of `reading` whose name names no unit and is no count or id.
fn find_unitless(reading: &Value) -> Vec<String> {
  const UNITS: [&str; 8] = ["Us", "Ms", "M", "S", "Deg", "Bytes", "Px", "PerS"];
  const COUNTS_AND_IDS: [&str; 22] = [
    "tick",
    "id",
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
    "storyId",
    "spawnId",
    "level",
    "gameVertex",
    "levelVertex",
    "rank",
    "reputation",
    "rounds",
    "forward",
  ];
  let mut names: Vec<String> = Vec::new();

  collect_number_names(reading.as_object().expect("an object"), &mut names);
  names.retain(|name| {
    let is_unit: bool = UNITS.iter().any(|unit| name.ends_with(unit));
    let is_counted: bool = COUNTS_AND_IDS.contains(&name.as_str()) || name.ends_with("Tick") || name.ends_with("Ticks");

    !is_unit && !is_counted
  });
  names
}

#[test]
fn answers_the_status_read_with_the_level_tick_and_camera() {
  let game: GameLoop<GameState> = start(state());
  let status: Value = read_status(&game, &show_nothing());

  assert_eq!(status["level"], "zaton");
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
fn assembles_the_status_reads_presentation_from_what_is_shown_alone() {
  let game: GameLoop<GameState> = start(state());
  let viewpoint: GameViewpoint = GameViewpoint::default();
  let now: Instant = Instant::now();

  viewpoint.stand_free(
    MovementCamera::looking_at(Vec3::new(300.0, 80.0, -40.0), Vec3::new(300.0, 80.0, -39.0)),
    now,
  );

  let status: Value = read_status(
    &game,
    &GameStatusShown::of(
      &viewpoint.get_followed(),
      now,
      false,
      &BTreeSet::from([GameDrawKind::Switch, GameDrawKind::Squads]),
      GameDebugView::AiLinks,
      GameStatusMeasured {
        memory: GameMemoryReading {
          committed_bytes: Some(1_800_000_000),
          working_set_bytes: Some(1_200_000_000),
          ..GameMemoryReading::default()
        },
        ..GameStatusMeasured::default()
      },
    ),
  );

  // The actor stands where the state holds it; the free camera where it was stood, flying at `noclip`'s speed.
  assert_eq!(status["camera"]["positionM"], json!([0.0, 0.0, 0.0]));
  assert_eq!(status["view"], "free");
  assert_eq!(status["freeCamera"]["positionM"], json!([300.0, 80.0, -40.0]));
  assert_eq!(status["freeCamera"]["forward"], json!([0.0, 0.0, 1.0]));
  assert_eq!(status["freeCamera"]["speedMPerS"], FlyMode::default().speed);
  assert_eq!(status["windowInput"], "off");
  assert_eq!(status["drawn"], json!(["squads", "switch"]));
  assert_eq!(status["debugView"], "ai_links");
  assert_eq!(status["memory"]["committedBytes"], 1_800_000_000_u64);
  assert_eq!(status["memory"]["workingSetBytes"], 1_200_000_000_u64);

  let nothing: Value = read_status(&game, &show_nothing());

  assert_eq!(nothing["drawn"], json!([]));
  assert_eq!(nothing["debugView"], "off");
}

#[test]
fn answers_the_status_read_with_the_loops_tick_times_by_span_in_microseconds() {
  let game: GameLoop<GameState> = start(state());

  wait_for_a_window(&game);

  let status: Value = read_status(&game, &show_ticks(&game));
  let ticks: &Value = &status["loop"];
  let names: Vec<&str> = ticks["spans"]
    .as_array()
    .expect("the spans")
    .iter()
    .filter_map(|span| span["name"].as_str())
    .collect();

  assert_eq!(names, ["tick", "step", "movement", "physics step", "alife", "frame"]);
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
  let game: GameLoop<GameState> = start(state());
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

  // Two iterations over a window of two seconds or a little more.
  let wakes: f64 = main["wakesPerS"].as_f64().expect("a rate once a window ended");

  assert!(wakes > 0.9 && wakes <= 1.0, "{wakes}");

  for figure in ["lastUs", "meanUs", "worstUs"] {
    assert!(main["spans"][0][figure].is_number(), "{figure} of {main}");
  }

  // One build: its latest known, its mean and rate not before a second of builds.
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
      ..RenderMemoryReport::default()
    },
    ..RenderFrameReport::default()
  };

  assert_eq!(
    serde_json::to_value(GameMemoryReading::of(
      Some(GameProcessMemory {
        committed: 1_800_000_000,
        working_set: Some(1_200_000_000),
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
    }),
    "a figure not read is null, never a zero"
  );

  let committed_alone: Value = serde_json::to_value(GameMemoryReading::of(
    Some(GameProcessMemory {
      committed: 1,
      working_set: None,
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
  let objects: &mut ObjectRegistry = &mut crowded.progress.objects;

  // More stalkers beside the player than any read lists.
  for index in 0..250_u16 {
    objects
      .create(
        record(
          format!("crowd_{index}"),
          ClsId::AiStlS,
          Vec3::new(1.0, 0.0, 0.0),
          1_000 + index,
        ),
        Some(LEVEL),
      )
      .expect("a free slot");
  }

  let game: GameLoop<GameState> = start(crowded);
  let lending: Lending = Lending::new();
  let mut read: GameControlRead = GameControlRead::default();
  let mut alife = |rows: Option<u64>| {
    answer(read.read(
      GameReadSubject::Alife { rows },
      &lending.lend(Some(&game)),
      &show_nothing(),
      "zaton",
    ))
    .expect("an A-Life reading")
  };
  let deadline: Instant = Instant::now() + WAIT;

  // Read until A-Life's first update brought the crowd online.
  while alife(Some(0))["status"]["online"].as_u64().unwrap_or_default() < 250 {
    assert!(Instant::now() < deadline, "the crowd never came online");
    std::thread::sleep(Duration::from_millis(5));
  }

  let count = |reading: &Value| reading["lists"]["objects"].as_array().map(Vec::len);

  assert_eq!(count(&alife(Some(3))), Some(3));
  assert_eq!(count(&alife(None)), Some(50), "the panel's rows unless given");
  assert_eq!(
    count(&alife(Some(GameReadSubject::MOST_ROWS))),
    Some(200),
    "the bound itself is read"
  );
}

#[test]
fn answers_an_object_read_with_why_there_is_none() {
  let game: GameLoop<GameState> = start(state());
  let lending: Lending = Lending::new();
  let mut read: GameControlRead = GameControlRead::default();
  let mut object = |object_id: u64| {
    answer(read.read(
      GameReadSubject::Object { object_id },
      &lending.lend(Some(&game)),
      &show_nothing(),
      "zaton",
    ))
  };
  let found: Value = object(1).expect("stalker_1");

  assert_eq!(found["id"], 1);
  assert_eq!(found["name"], "stalker_1");
  assert_eq!(found["positionM"], json!([0.0, 0.0, 20.0]));
  assert_eq!(found["switching"], "byDistance");
  assert_eq!(
    object(9_999).err().as_deref(),
    Some("No object 9999: the registry holds none by that id, or let it go")
  );
  assert_eq!(
    ObjectId::of_raw(GameReadSubject::MOST_OBJECT_ID + 1),
    None,
    "the wire's bound is the id's"
  );
}

#[test]
fn fails_a_read_of_what_no_running_game_holds() {
  let lending: Lending = Lending::new();
  let mut read: GameControlRead = GameControlRead::default();
  let mut fail =
    |subject: GameReadSubject| answer(read.read(subject, &lending.lend(None), &show_nothing(), "zaton")).err();

  for subject in [
    GameReadSubject::Status,
    GameReadSubject::Alife { rows: None },
    GameReadSubject::Object { object_id: 1 },
  ] {
    assert_eq!(fail(subject).as_deref(), Some(GameControlRead::OPENING));
  }

  assert_eq!(
    fail(GameReadSubject::Weather).as_deref(),
    Some(GameConsoleState::NO_GAME)
  );
  assert_eq!(
    fail(GameReadSubject::Sound { voices: None }).as_deref(),
    Some(GameConsoleState::NO_GAME)
  );
}

#[test]
fn fails_a_loop_read_whose_loop_stopped_before_answering() {
  let mut faulting: GameState = state();

  // A game with no record of its player faults at its first step, which ends the loop's thread.
  faulting.progress.player = ObjectId::of_index(9_999);

  let game: GameLoop<GameState> = start(faulting);
  let deadline: Instant = Instant::now() + WAIT;

  while game.get_feed().get_status() == LoopStatus::Running {
    assert!(Instant::now() < deadline, "the loop never stopped");
    std::thread::sleep(Duration::from_millis(1));
  }

  let lending: Lending = Lending::new();

  assert_eq!(
    answer(GameControlRead::default().read(
      GameReadSubject::Status,
      &lending.lend(Some(&game)),
      &show_nothing(),
      "zaton",
    ))
    .err()
    .as_deref(),
    Some(GameControlRead::LOST)
  );
}

#[test]
fn answers_two_sound_reads_within_the_period_with_one_audio_request() {
  let lending: Lending = Lending::new();
  let view: PlayingView = PlayingView { voices: vec![voice(1)] };
  let server: CountingServer = CountingServer::default();
  let mut read: GameControlRead = GameControlRead::default();
  let start: Instant = Instant::now();
  let mut sound = |at: Instant| {
    answer(read.read(
      GameReadSubject::Sound { voices: None },
      &GamePanelLent {
        sound_view: &view,
        audio: Some(&server),
        now: at,
        ..lending.lend(None)
      },
      &show_nothing(),
      "zaton",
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
  let reading: Value = answer(GameControlRead::default().read(
    GameReadSubject::Sound {
      voices: Some(GameReadSubject::MOST_ROWS),
    },
    &GamePanelLent {
      sound_view: &view,
      audio: Some(&server),
      ..lending.lend(None)
    },
    &show_nothing(),
    "zaton",
  ))
  .expect("a sound reading");

  assert_eq!(reading["report"]["voices"].as_array().map(Vec::len), Some(200));
  assert_eq!(
    reading["report"]["voices"][0]["sound"], "sound_249",
    "the loudest first"
  );
  assert_eq!(reading["unlistedVoices"], 50);
}

/// The frame read of `report` and `process`'s memory, its `sections` and `seconds` asked.
fn read_frame(
  report: Option<RenderFrameReport>,
  process: Option<GameProcessMemory>,
  sections: Option<Vec<GameFrameSection>>,
  seconds: Option<f32>,
) -> Value {
  let lending: Lending = Lending::new();

  if let Some(report) = &report {
    lending.frame_times.lock().expect("the times").push(&report.frame_times);
  }

  answer(GameControlRead::default().read(
    GameReadSubject::Frame { sections, seconds },
    &GamePanelLent {
      frame_report: report.map(Arc::new),
      process_memory: process,
      ..lending.lend(None)
    },
    &show_nothing(),
    "zaton",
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
    adapter: String::from("a GPU"),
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
  assert!(shown.get("cpuTimes").is_none(), "no per-frame list");
  assert!(shown["groups"].is_null() && shown["graph"].is_null(), "{shown}");
  assert!(
    shown["graphAbsent"].is_null(),
    "the graph not asked has no reason: {shown}"
  );

  let asked: Value = read_frame(Some(report), None, Some(vec![GameFrameSection::Groups]), Some(1.0));

  assert!(asked["groups"].is_array());
  assert!(asked["frameTimes"].is_null() && asked["widthPx"].is_null(), "{asked}");
}

#[test]
fn keeps_the_frame_times_for_the_longest_span_a_read_may_ask() {
  assert!(Duration::from_secs_f32(GameReadSubject::MOST_SECONDS) <= GameFrameTimes::KEPT);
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
      Some(GameProcessMemory {
        committed: 4_096,
        working_set: Some(2_048),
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
fn says_a_value_not_known_as_null_and_leaves_no_field_out_of_any_reading() {
  let graphed: RenderFrameReport = RenderFrameReport {
    gpu_time: Some(5.0),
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
  ];

  // The same fields whether every value is known or none is, and whatever was asked.
  assert_eq!(
    list_keys(&read_frame(
      Some(graphed),
      Some(GameProcessMemory {
        committed: 1,
        working_set: Some(1),
      }),
      Some(every),
      None
    )),
    list_keys(&read_frame(None, None, Some(Vec::new()), None))
  );

  let game: GameLoop<GameState> = start(state());
  let viewpoint: GameViewpoint = GameViewpoint::default();

  viewpoint.stand_free(MovementCamera::looking_at(Vec3::ZERO, Vec3::Z), Instant::now());

  let flying: GameStatusShown = GameStatusShown::of(
    &viewpoint.get_followed(),
    Instant::now(),
    true,
    &BTreeSet::new(),
    GameDebugView::Final,
    GameStatusMeasured::default(),
  );

  assert_eq!(
    list_keys(&read_status(&game, &flying)),
    list_keys(&read_status(&game, &show_nothing()))
  );

  // The loop's tick times hold the same fields before a tick is timed and once a second of them ran.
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

  // The main thread's times hold the same fields, and list every span, before any is timed and once a second ran.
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
  assert!(unread["main"]["wakesPerS"].is_null() && unread["main"]["buildsPerS"].is_null());
  assert!(unread["main"]["spans"][0]["lastUs"].is_null());
  assert!(
    unread["memory"]["workingSetBytes"].is_null(),
    "present and null though not read"
  );

  let lending: Lending = Lending::new();
  let server: CountingServer = CountingServer::default();
  let heard: PlayingView = PlayingView { voices: vec![voice(1)] };
  let sound = |view: &dyn GameSoundView| {
    answer(GameControlRead::default().read(
      GameReadSubject::Sound { voices: None },
      &GamePanelLent {
        sound_view: view,
        audio: Some(&server),
        ..lending.lend(None)
      },
      &show_nothing(),
      "zaton",
    ))
    .expect("a sound reading")
  };

  assert_eq!(
    list_keys(&sound(&heard)),
    list_keys(&sound(&crate::tests::fixtures::StillView))
  );
}

#[test]
fn names_the_unit_of_every_number_in_the_games_own_readings_or_counts_it() {
  let game: GameLoop<GameState> = start(state());
  let lending: Lending = Lending::new();
  let viewpoint: GameViewpoint = GameViewpoint::default();

  viewpoint.stand_free(MovementCamera::looking_at(Vec3::ZERO, Vec3::Z), Instant::now());

  wait_for_a_window(&game);

  let status: Value = read_status(
    &game,
    &GameStatusShown::of(
      &viewpoint.get_followed(),
      Instant::now(),
      true,
      &BTreeSet::new(),
      GameDebugView::Final,
      GameStatusMeasured {
        memory: GameMemoryReading {
          committed_bytes: Some(2),
          working_set_bytes: Some(1),
          ..GameMemoryReading::default()
        },
        tick_times: Some(GameTickTimes::read(&game)),
        main_times: time_the_main_thread(),
      },
    ),
  );
  let object: Value = answer(GameControlRead::default().read(
    GameReadSubject::Object { object_id: 1 },
    &lending.lend(Some(&game)),
    &show_nothing(),
    "zaton",
  ))
  .expect("stalker_1");

  // The time factor is game seconds a real second, a ratio.
  assert_eq!(find_unitless(&status), ["timeFactor"]);
  assert!(
    find_unitless(&object).iter().all(|name| name == "health"),
    "a creature's health is its record's own scale: {object}"
  );
}
