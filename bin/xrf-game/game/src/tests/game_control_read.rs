use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;
use xrf_audio::AudioSceneReport;
use xrf_error::XrfResult;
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
use crate::control::game_read_pending::GameReadPending;
use crate::control::game_read_reply::GameReadReply;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::draw::game_debug_view::GameDebugView;
use crate::draw::game_draw_kind::GameDrawKind;
use crate::memory::game_process_memory::GameProcessMemory;
use crate::render::game_frame_times::GameFrameTimes;
use crate::sound::game_sound_server::GameSoundServer;
use crate::sound::game_sound_view::GameSoundView;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{ACTOR_VIEW, LEVEL, NOTHING_DRAWN, StillView, record, state};
use crate::view::game_viewpoint::GameViewpoint;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// A loop stepping `state`.
fn start(state: GameState) -> GameLoop<GameState> {
  let clock: LoopClock = LoopClock::new(Instant::now(), LoopClock::DEFAULT_TICK_RATE);

  GameLoop::start(LoopStepper::new(clock.get_step(), state), clock, LoopSession::default()).expect("the loop starts")
}

/// What a build lends with `store` and `frame_times`, `game_loop` running or none, no audio, no level heard and no
/// frame reported, at `now`.
fn lend<'a>(
  store: &'a GameSettingsStore,
  frame_times: &'a Mutex<GameFrameTimes>,
  game_loop: Option<&'a GameLoop<GameState>>,
  now: Instant,
) -> GamePanelLent<'a> {
  GamePanelLent {
    settings: store,
    frame_times,
    weather_view: &StillView,
    pick_view: &StillView,
    sound_view: &StillView,
    game_loop,
    weather: None,
    audio: None,
    frame_report: None,
    click: None,
    inspected: None,
    viewpoint: &ACTOR_VIEW,
    is_window_input: true,
    drawn: &NOTHING_DRAWN,
    debug_view: GameDebugView::Final,
    process_memory: None,
    now,
  }
}

/// `reply`'s answer, polled until the loop answers a read asked of it.
fn answer(reply: GameReadReply) -> Result<Value, String> {
  let mut pending: GameReadPending = match reply {
    GameReadReply::Now(answer) => return answer,
    GameReadReply::Later(pending) => pending,
  };
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(answer) = pending.try_take() {
      return answer;
    }

    assert!(Instant::now() < deadline, "the loop never answered");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// A view showing scene 1, heard, playing `voices`.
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

/// An audio that has not taken any scene, counting how often it is asked.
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

#[test]
fn answers_the_status_read_with_the_level_tick_and_camera() {
  let game: GameLoop<GameState> = start(state());
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let status: Value = answer(GameControlRead::default().read(
    GameReadSubject::Status,
    &lend(&store, &frame_times, Some(&game), Instant::now()),
    "zaton",
  ))
  .expect("a status");

  assert_eq!(status["level"], "zaton");
  assert!(status["tick"].is_u64());
  assert_eq!(status["timeOfDay"].as_str().map(str::len), Some(5), "{status}");
  assert_eq!(status["camera"]["position"], serde_json::json!([0.0, 0.0, 0.0]));
  assert_eq!(status["camera"]["forward"], serde_json::json!([0.0, 0.0, 1.0]));
  assert_eq!(status["camera"]["headingDeg"], 0.0);
  assert_eq!(status["alife"]["objects"], 51);
  assert!(status["alife"]["untilUpdateMs"].is_u64());
  assert_eq!(status["isReplaying"], false);
  assert_eq!(status["view"], "actor");
  assert!(status["freeCamera"].is_null(), "{status}");
  assert_eq!(status["windowInput"], "on");
}

#[test]
fn tells_in_the_status_read_whether_the_windows_input_plays() {
  let game: GameLoop<GameState> = start(state());
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let status: Value = answer(GameControlRead::default().read(
    GameReadSubject::Status,
    &GamePanelLent {
      is_window_input: false,
      ..lend(&store, &frame_times, Some(&game), Instant::now())
    },
    "zaton",
  ))
  .expect("a status");

  assert_eq!(status["windowInput"], "off");
}

#[test]
fn names_in_the_status_read_what_the_tools_draw_into_the_view() {
  let game: GameLoop<GameState> = start(state());
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let read = |drawn: &BTreeSet<GameDrawKind>| -> Value {
    answer(GameControlRead::default().read(
      GameReadSubject::Status,
      &GamePanelLent {
        drawn,
        ..lend(&store, &frame_times, Some(&game), Instant::now())
      },
      "zaton",
    ))
    .expect("a status")
  };

  assert_eq!(read(&BTreeSet::new())["drawn"], serde_json::json!([]));
  assert_eq!(
    read(&BTreeSet::from([GameDrawKind::Switch, GameDrawKind::Squads]))["drawn"],
    serde_json::json!(["squads", "switch"])
  );
}

#[test]
fn names_in_the_status_read_the_debug_view_the_view_shows_off_for_the_normal_picture() {
  let game: GameLoop<GameState> = start(state());
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let read = |debug_view: GameDebugView| -> Value {
    answer(GameControlRead::default().read(
      GameReadSubject::Status,
      &GamePanelLent {
        debug_view,
        ..lend(&store, &frame_times, Some(&game), Instant::now())
      },
      "zaton",
    ))
    .expect("a status")
  };

  assert_eq!(read(GameDebugView::Final)["debugView"], "off");
  assert_eq!(read(GameDebugView::AiLinks)["debugView"], "ai_links");
}

#[test]
fn tells_in_the_status_read_the_memory_the_readout_shows_in_bytes() {
  let game: GameLoop<GameState> = start(state());
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let report: Arc<RenderFrameReport> = Arc::new(RenderFrameReport {
    memory: RenderMemoryReport {
      used: Some(3_000_000_000),
      budget: Some(15_000_000_000),
      allocated: Some(2_500_000_000),
      ..RenderMemoryReport::default()
    },
    ..RenderFrameReport::default()
  });
  let read = |process_memory: Option<GameProcessMemory>, frame_report: Option<Arc<RenderFrameReport>>| -> Value {
    answer(GameControlRead::default().read(
      GameReadSubject::Status,
      &GamePanelLent {
        frame_report,
        process_memory,
        ..lend(&store, &frame_times, Some(&game), Instant::now())
      },
      "zaton",
    ))
    .expect("a status")
  };
  let status: Value = read(
    Some(GameProcessMemory {
      committed: 1_800_000_000,
    }),
    Some(Arc::clone(&report)),
  );

  assert_eq!(
    status["memory"],
    serde_json::json!({
      "committedBytes": 1_800_000_000_u64,
      "gpuUsedBytes": 3_000_000_000_u64,
      "gpuBudgetBytes": 15_000_000_000_u64,
      "rendererAllocatedBytes": 2_500_000_000_u64,
    })
  );
  assert_eq!(
    read(None, None)["memory"],
    serde_json::json!({
      "committedBytes": null,
      "gpuUsedBytes": null,
      "gpuBudgetBytes": null,
      "rendererAllocatedBytes": null,
    }),
    "a figure not read is null, never a zero"
  );
}

#[test]
fn reads_both_cameras_in_the_status_while_a_free_camera_flies() {
  let game: GameLoop<GameState> = start(state());
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let viewpoint: GameViewpoint = GameViewpoint::default();
  let now: Instant = Instant::now();

  viewpoint.stand_free(
    MovementCamera::looking_at(Vec3::new(300.0, 80.0, -40.0), Vec3::new(300.0, 80.0, -39.0)),
    now,
  );

  let status: Value = answer(GameControlRead::default().read(
    GameReadSubject::Status,
    &GamePanelLent {
      viewpoint: &viewpoint,
      ..lend(&store, &frame_times, Some(&game), now)
    },
    "zaton",
  ))
  .expect("a status");

  // The actor stands where the state holds it; the free camera where it was stood, flying at `noclip`'s speed.
  assert_eq!(status["camera"]["position"], serde_json::json!([0.0, 0.0, 0.0]));
  assert_eq!(status["view"], "free");
  assert_eq!(
    status["freeCamera"]["position"],
    serde_json::json!([300.0, 80.0, -40.0])
  );
  assert_eq!(status["freeCamera"]["forward"], serde_json::json!([0.0, 0.0, 1.0]));
  assert_eq!(status["freeCamera"]["speedMPerS"], FlyMode::default().speed);
}

#[test]
fn answers_an_alife_read_with_as_many_rows_as_asked_up_to_the_bound() {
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
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut read: GameControlRead = GameControlRead::default();
  let mut alife = |rows: Option<u64>| {
    answer(read.read(
      GameReadSubject::Alife { rows },
      &lend(&store, &frame_times, Some(&game), Instant::now()),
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
    count(&alife(Some(u64::MAX))),
    Some(GameControlRead::MOST_ROWS),
    "held to the bound however many are asked"
  );
}

#[test]
fn answers_an_object_read_with_why_there_is_none() {
  let game: GameLoop<GameState> = start(state());
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut read: GameControlRead = GameControlRead::default();
  let mut object = |object_id: u64| {
    answer(read.read(
      GameReadSubject::Object { object_id },
      &lend(&store, &frame_times, Some(&game), Instant::now()),
      "zaton",
    ))
  };
  let found: Value = object(1).expect("stalker_1");

  assert_eq!(found["id"], 1);
  assert_eq!(found["name"], "stalker_1");
  assert_eq!(found["position"], serde_json::json!([0.0, 0.0, 20.0]));
  assert_eq!(found["switching"], "byDistance");
  assert_eq!(
    object(9_999).err().as_deref(),
    Some("No object 9999: the registry holds none by that id, or let it go")
  );
}

#[test]
fn refuses_an_object_id_past_53_bits_before_asking_the_loop() {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let game: GameLoop<GameState> = start(state());
  let reply: GameReadReply = GameControlRead::default().read(
    GameReadSubject::Object { object_id: u64::MAX },
    &lend(&store, &frame_times, Some(&game), Instant::now()),
    "zaton",
  );

  assert!(
    matches!(&reply, GameReadReply::Now(Err(reason)) if reason.starts_with("18446744073709551615 is no object id")),
    "{reply:?}"
  );
  assert_eq!(ObjectId::of_raw(u64::MAX), None);
}

#[test]
fn fails_a_loop_read_while_no_game_runs() {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut read: GameControlRead = GameControlRead::default();
  let mut fail = |subject: GameReadSubject| {
    answer(read.read(subject, &lend(&store, &frame_times, None, Instant::now()), "zaton")).err()
  };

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
  assert_eq!(
    fail(GameReadSubject::Frame {
      sections: None,
      seconds: None
    })
    .as_deref(),
    Some("no frame reported yet")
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

  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());

  assert_eq!(
    answer(GameControlRead::default().read(
      GameReadSubject::Status,
      &lend(&store, &frame_times, Some(&game), Instant::now()),
      "zaton",
    ))
    .err()
    .as_deref(),
    Some(GameReadPending::LOST)
  );
}

#[test]
fn answers_two_sound_reads_within_the_period_with_one_audio_request() {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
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
        ..lend(&store, &frame_times, None, at)
      },
      "zaton",
    ))
    .expect("a sound reading")
  };

  assert_eq!(sound(start)["ageMs"], 0);

  let again: Value = sound(start + Duration::from_millis(100));

  assert_eq!(again["ageMs"], 100, "the last read, with its age");
  assert_eq!(again["unheard"], "The audio has not taken scene 1 yet");
  assert_eq!(server.asked.get(), 1, "the audio is asked once within the period");
  assert_eq!(sound(start + Duration::from_millis(250))["ageMs"], 0);
  assert_eq!(server.asked.get(), 2);
}

#[test]
fn lists_at_most_two_hundred_voices_however_many_are_asked() {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let view: PlayingView = PlayingView {
    voices: (0..250).map(voice).collect(),
  };
  let server: CountingServer = CountingServer::default();
  let reading: Value = answer(GameControlRead::default().read(
    GameReadSubject::Sound { voices: Some(u64::MAX) },
    &GamePanelLent {
      sound_view: &view,
      audio: Some(&server),
      ..lend(&store, &frame_times, None, Instant::now())
    },
    "zaton",
  ))
  .expect("a sound reading");

  assert_eq!(
    reading["report"]["voices"].as_array().map(Vec::len),
    Some(GameControlRead::MOST_ROWS)
  );
  assert_eq!(
    reading["report"]["voices"][0]["sound"], "sound_249",
    "the loudest first"
  );
  assert_eq!(reading["unlistedVoices"], 50);
}

#[test]
fn answers_a_frame_read_with_the_summary_and_the_sections_asked() {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let report: Arc<RenderFrameReport> = Arc::new(RenderFrameReport {
    frame_times: vec![16.0, 17.0, 40.0],
    cpu_times: vec![4.0, 4.0, 4.0],
    cpu_time: 4.0,
    width: 3840,
    adapter: String::from("a GPU"),
    ..RenderFrameReport::default()
  });

  frame_times.lock().expect("the times").push(&report.frame_times);

  let mut read: GameControlRead = GameControlRead::default();
  let mut frame = |sections: Option<Vec<GameFrameSection>>, seconds: Option<f32>| {
    answer(read.read(
      GameReadSubject::Frame { sections, seconds },
      &GamePanelLent {
        frame_report: Some(Arc::clone(&report)),
        ..lend(&store, &frame_times, None, Instant::now())
      },
      "zaton",
    ))
  };
  let shown: Value = frame(None, None).expect("a frame reading");

  assert_eq!(shown["frameTimes"]["frames"], 3);
  assert_eq!(shown["frameTimes"]["medianMs"], 17.0);
  assert_eq!(shown["cpuTimeMs"], 4.0);
  assert_eq!(shown["width"], 3840);
  assert_eq!(shown["adapter"], "a GPU");
  assert!(shown.get("cpuTimes").is_none(), "no per-frame list");
  assert!(shown.get("groups").is_none() && shown.get("graph").is_none(), "{shown}");

  let asked: Value = frame(Some(vec![GameFrameSection::Groups]), Some(1.0)).expect("a frame reading");

  assert!(asked["groups"].is_array());
  assert!(
    asked.get("frameTimes").is_none() && asked.get("width").is_none(),
    "{asked}"
  );
}

#[test]
fn answers_the_frame_reads_memory_section_with_the_processs_commit_in_bytes() {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut read: GameControlRead = GameControlRead::default();
  let mut frame = |sections: Vec<GameFrameSection>| {
    answer(read.read(
      GameReadSubject::Frame {
        sections: Some(sections),
        seconds: None,
      },
      &GamePanelLent {
        frame_report: Some(Arc::new(RenderFrameReport::default())),
        process_memory: Some(GameProcessMemory { committed: 4_096 }),
        ..lend(&store, &frame_times, None, Instant::now())
      },
      "zaton",
    ))
    .expect("a frame reading")
  };

  assert_eq!(frame(vec![GameFrameSection::Memory])["processCommittedBytes"], 4_096);
  assert!(
    frame(vec![GameFrameSection::Groups])
      .get("processCommittedBytes")
      .is_none()
  );
}

#[test]
fn refuses_a_frame_read_over_more_seconds_than_are_kept() {
  let store: GameSettingsStore = GameSettingsStore::new(GameSettings::default(), Vec::new());
  let frame_times: Mutex<GameFrameTimes> = Mutex::new(GameFrameTimes::default());
  let mut read: GameControlRead = GameControlRead::default();

  for seconds in [1.0e30, f32::MAX, 10.5, 0.0, -1.0] {
    let refused: Option<String> = answer(read.read(
      GameReadSubject::Frame {
        sections: None,
        seconds: Some(seconds),
      },
      &GamePanelLent {
        frame_report: Some(Arc::new(RenderFrameReport::default())),
        ..lend(&store, &frame_times, None, Instant::now())
      },
      "zaton",
    ))
    .err();

    assert!(
      refused
        .as_deref()
        .is_some_and(|reason| reason.ends_with("is no span: give seconds above 0 and at most 10")),
      "{seconds}: {refused:?}"
    );
  }
}
