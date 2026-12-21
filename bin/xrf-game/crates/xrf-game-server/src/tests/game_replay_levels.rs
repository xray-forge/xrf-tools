//! The levels a replay enters, read by the server at the tick the replay waits for each: to every digest of the
//! recording, under a load its view releases, stopped while one is read, and ended by one that does not read.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use uuid::Uuid;
use xrf_game_loop::{LoopCommandLog, LoopPace, LoopReplay, LoopStatus};
use xrf_game_movement::MovementMode;
use xrf_game_state::{GameCommand, GamePauseReason, GameRules, GameState, GameStateDigest};
use xrf_job::testing::create_test_pool;
use xrf_testing::GeneratedResources;

use crate::fixtures::fixture_game_server::create_played_server_with;
use crate::fixtures::fixture_server::WAIT;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::save::file::game_save_codec::GameSaveCodec;
use crate::save::file::game_save_round_trip::GameSaveRoundTrip;
use crate::session::game_session::GameSession;
use crate::session::record::game_recorder::GameRecorder;
use crate::session::record::game_recorder_end::GameRecorderEnd;
use crate::session::record::game_recording_file::GameRecordingFile;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_replay::GameReplay;
use crate::session::record::game_replay_session::GameReplaySession;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};
use crate::tests::fixtures::ShownParts;
use crate::tests::session::fixtures::{collision_bytes, geometry_bytes, level_bytes};

/// Ticks the test replay enters `jupiter` and then `zaton` again at.
const ENTERED_AT: [u64; 2] = [50, 150];

/// Tick the test replay ends at.
const END: u64 = 260;

/// Returns the files of both levels of the test graph, each the fixtures' floor with nothing drawn.
fn level_files() -> [(&'static str, Vec<u8>); 6] {
  [
    ("levels/zaton/level", level_bytes()),
    ("levels/zaton/level.geom", geometry_bytes()),
    ("levels/zaton/level.cform", collision_bytes()),
    ("levels/jupiter/level", level_bytes()),
    ("levels/jupiter/level.geom", geometry_bytes()),
    ("levels/jupiter/level.cform", collision_bytes()),
  ]
}

/// Returns the replay of a session that only entered `jupiter` and then `zaton` again.
fn replay() -> LoopReplay<GameState> {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log
    .push_awaited(ENTERED_AT[0], String::from("jupiter"))
    .expect("in order");
  log
    .push_awaited(ENTERED_AT[1], String::from("zaton"))
    .expect("in order");
  log.end_at(END);

  log.into()
}

/// Returns the codec `session`'s saves are written by.
fn codec(session: &GameSession) -> GameSaveCodec {
  GameSaveCodec {
    context: Arc::clone(&session.save_context),
  }
}

/// Creates the recorder of `session`, a replay to [`END`], to `file`.
fn recorder(file: &Path, session: &GameSession) -> GameRecorder {
  let header: GameRecordingHeader = GameRecordingHeader {
    version: GameRecordingHeader::VERSION,
    spawn: String::from("all"),
    spawn_guid: Uuid::nil(),
    seed: 7,
    rules: GameRules::default(),
    mode: MovementMode::Fly,
    tick_rate: 100,
    fields: Vec::new(),
  };

  GameRecorder::open(
    GameRecordingFile::create(file, &header).expect("the recording starts"),
    codec(session),
    &session.state,
  )
  .expect("the recording's header is written")
  .ending_at(GameRecorderEnd { tick: END, loads: 0 })
}

/// Returns `server`'s running game.
fn simulation<P: GameLoadParts>(server: &GameServer<P>) -> &GameSimulation {
  server.get_simulation().expect("a game runs")
}

/// Returns the tick `server`'s loop stands at.
fn read_tick<P: GameLoadParts>(server: &GameServer<P>) -> u64 {
  simulation(server).get_latest().expect("a frame").tick
}

/// Pumps `server` until its replay begins to read the level it waits for, returning the load and the level's name.
fn wait_level<P: GameLoadParts>(server: &mut GameServer<P>) -> (GameLoadId, String) {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    server.wait(WAIT);
    server.pump().expect("the replay runs on");

    for notice in server.take_notices() {
      if let GameServerNotice::Loading {
        load,
        kind: GameLoadKind::Travel,
        name,
        ..
      } = notice
      {
        return (load, name);
      }
    }

    assert!(Instant::now() < deadline, "the replay never asked for a level");
  }
}

/// Pumps `server` until its replay entered the level it waited for, returning the level's name.
fn wait_entered<P: GameLoadParts>(server: &mut GameServer<P>) -> String {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    for notice in server.take_notices() {
      match notice {
        GameServerNotice::Entered(entered) => return entered.name,
        GameServerNotice::Failed { failure, .. } => panic!("{failure}"),
        _ => {}
      }
    }

    assert!(Instant::now() < deadline, "the replay never entered the level");
    server.wait(WAIT);
    server.pump().expect("the replay runs on");
  }
}

/// Runs `server`'s fast-forwarded replay to its end, each level asked for and entered at its tick.
fn run_to_end(server: &mut GameServer<()>) {
  for (tick, level) in ENTERED_AT.into_iter().zip(["jupiter", "zaton"]) {
    assert_eq!(wait_level(server).1, level);
    // The loop stands at the tick that takes the level until a pump supplies it.
    assert_eq!(read_tick(server), tick, "asked for at its tick and not before");
    assert_eq!(wait_entered(server), level);
    assert_eq!(simulation(server).get_level(), level);
  }

  let deadline: Instant = Instant::now() + WAIT;

  while simulation(server).get_loop().is_replaying() {
    assert!(Instant::now() < deadline, "the replay never ended");
    std::thread::sleep(Duration::from_millis(1));
  }

  server.pump().expect("the game plays on");
}

#[test]
fn replays_two_level_changes_to_every_digest_saved_and_loaded_back_and_recorded_again() {
  let recordings: PathBuf = GeneratedResources::path("game/server-replay-levels/recordings");
  let file: PathBuf = recordings.join("levels.jsonl");
  let again: PathBuf = recordings.join("again.jsonl");
  let mut recorded: GameServer<()> = create_played_server_with("replay-levels-recorded", &level_files(), |session| {
    session.loop_session.observer = Some(Box::new(recorder(&file, session)));
    session.loop_session.replay = Some(replay());
    session.loop_session.is_fast_forward = true;
  });

  run_to_end(&mut recorded);
  drop(recorded);

  let mut verdict: GameReplayVerdictSlot = GameReplayVerdictSlot::default();
  let mut replayed: GameServer<()> = create_played_server_with("replay-levels", &level_files(), |session| {
    let read: GameReplay = GameReplay::read(&file).expect("the recording reads back");
    let spans: Vec<Range<u64>> = read.list_spans();
    let GameReplaySession {
      session: loop_session,
      verdict: shared,
    } = read
      .into_session(Some(recorder(&again, session)), &codec(session))
      .expect("a session");

    verdict = shared;
    session.loop_session = loop_session;
    session.loop_session.round_trip = Some(Box::new(GameSaveRoundTrip::new(
      70,
      &spans,
      codec(session),
      file.clone(),
    )));
    session.loop_session.is_fast_forward = true;
  });

  run_to_end(&mut replayed);

  let verdict: GameReplayVerdict = verdict.get().expect("a verdict at the recording's end").clone();

  assert_eq!(verdict.parted_at, None);
  assert_eq!(verdict.matched as u64, END / GameStateDigest::INTERVAL);

  drop(replayed);

  let text: String = xrf_fs::read_to_string(&file).expect("the recording reads");

  assert!(text.contains(r#"{"replace_level":{"level":"jupiter"}}"#), "{text}");
  assert_eq!(xrf_fs::read_to_string(&again).expect("the recording again reads"), text);
}

#[test]
fn holds_a_replay_one_tick_into_each_level_it_enters_until_its_view_releases_it() {
  let mut server: GameServer<ShownParts> =
    create_played_server_with("replay-levels-shown", &level_files(), |session| {
      session.loop_session.replay = Some(replay());
      session.loop_session.is_fast_forward = true;
    });

  for (tick, level) in ENTERED_AT.into_iter().zip(["jupiter", "zaton"]) {
    let (load, name) = wait_level(&mut server);

    assert_eq!(name, level);
    assert_eq!(read_tick(&server), tick);
    assert_eq!(wait_entered(&mut server), level);
    assert_eq!(server.get_stage(), GameFlowStage::Loading, "its view still shows it");

    // Time enough for a fast-forwarded loop let go to run many ticks.
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(
      read_tick(&server),
      tick + 1,
      "only the tick that takes the level is stepped"
    );
    assert!(simulation(&server).get_pace().is_still_by(GamePauseReason::LOAD));

    server.release(load);
    assert_eq!(server.get_stage(), GameFlowStage::Playing);
  }
}

/// Asserts that `server`'s loop, stepping many ticks for the developer across the level change `load`, stands by the
/// developer's hold alone once the change is released, its step ended by the change.
fn assert_step_ended(server: &mut GameServer<ShownParts>, load: GameLoadId) {
  wait_entered(server);
  server.release(load);

  // Answered once the loop took the release sent before it.
  simulation(server)
    .get_loop()
    .snapshot(|_| ())
    .recv_timeout(WAIT)
    .expect("the loop answers");

  let pace: LoopPace = simulation(server).get_pace();

  assert!(
    matches!(&pace, LoopPace::Paused { holds, .. } if holds.as_slice() == [GamePauseReason::DEVELOPER]),
    "{pace:?}"
  );
}

#[test]
fn ends_a_developers_step_at_a_replayed_level_change_and_keeps_the_developers_hold() {
  let mut server: GameServer<ShownParts> =
    create_played_server_with("replay-levels-stepped", &level_files(), |session| {
      session.loop_session.replay = Some(replay());
      session.loop_session.is_fast_forward = true;
      session.loop_session.paused_by = Some(GamePauseReason::DEVELOPER);
    });

  drop(simulation(&server).get_loop().step(GamePauseReason::DEVELOPER, 100));

  let (load, _) = wait_level(&mut server);

  assert_step_ended(&mut server, load);
  assert_eq!(
    read_tick(&server),
    ENTERED_AT[0] + 1,
    "only the tick that takes the level is stepped"
  );
}

#[test]
fn ends_a_developers_step_at_a_live_level_change_as_at_a_replayed_one() {
  let mut server: GameServer<ShownParts> = create_played_server_with("live-level-stepped", &level_files(), |session| {
    session.loop_session.paused_by = Some(GamePauseReason::DEVELOPER);
  });

  drop(
    simulation(&server)
      .get_loop()
      .step(GamePauseReason::DEVELOPER, 1_000_000),
  );
  server.travel("jupiter").expect("the level is read");

  let (load, _) = wait_level(&mut server);

  assert_step_ended(&mut server, load);
}

#[test]
fn stops_a_replay_while_the_level_it_waits_for_is_read() {
  let mut server: GameServer<()> = create_played_server_with("replay-levels-stopped", &level_files(), |session| {
    session.loop_session.replay = Some(replay());
  });

  wait_level(&mut server);

  assert_eq!(server.get_stage(), GameFlowStage::Loading);
  assert!(
    simulation(&server)
      .get_loop()
      .snapshot(|_| ())
      .recv_timeout(WAIT)
      .is_ok(),
    "the waiting loop answers"
  );

  server.stop();

  assert!(matches!(server.take_notices().as_slice(), [GameServerNotice::Stopped]));
  assert_eq!(server.get_stage(), GameFlowStage::Menu);
}

#[test]
fn ends_a_replay_whose_level_does_not_read_with_the_reason() {
  let mut server: GameServer<()> = create_played_server_with("replay-levels-missing", &[], |session| {
    session.loop_session.replay = Some(replay());
    session.loop_session.is_fast_forward = true;
  });

  wait_level(&mut server);

  let deadline: Instant = Instant::now() + WAIT;
  let failure: String = loop {
    server.wait(WAIT);

    if let Err(error) = server.pump() {
      break error.to_string();
    }

    assert!(Instant::now() < deadline, "the replay never ended");
  };

  assert!(failure.contains("faulted at tick 50"), "{failure}");
  assert!(failure.contains("jupiter"), "{failure}");
  assert!(matches!(
    simulation(&server).get_status(),
    LoopStatus::Faulted { tick: 50, .. }
  ));
  assert!(
    matches!(server.take_notices().as_slice(), [GameServerNotice::Failed { .. }]),
    "the level is read once"
  );
}

#[test]
fn refuses_to_travel_in_a_replay() {
  let mut server: GameServer<()> = create_played_server_with("replay-levels-travel", &level_files(), |session| {
    session.loop_session.replay = Some(replay());
    session.loop_session.paused_by = Some(GamePauseReason::DEVELOPER);
  });

  assert!(
    server
      .travel("jupiter")
      .expect_err("refused")
      .to_string()
      .contains("only where its recording did")
  );
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
}

#[test]
fn travels_seamlessly_to_a_level_still_held_the_loop_playing_on_and_the_view_told_first() {
  let mut server: GameServer<ShownParts> = create_played_server_with("seamless-travel", &level_files(), |_| {});
  let host: Arc<GameHost> = Arc::clone(simulation(&server).get_levels().get_host());
  let held: GameLevel = GameLevel::open(&host, "jupiter", &create_test_pool(1)).expect("the level opens");

  server.travel("jupiter").expect("a settled game travels");

  let load: GameLoadId = match server.take_notices().as_slice() {
    [
      GameServerNotice::Loading {
        load,
        kind: GameLoadKind::SeamlessTravel,
        ..
      },
    ] => *load,
    _ => panic!("a travel to a level held is told as one seamless load"),
  };
  let deadline: Instant = Instant::now() + WAIT;
  let mut told: Vec<&str> = Vec::new();

  while !told.contains(&"entered") {
    assert!(
      !simulation(&server).get_pace().is_held_by(GamePauseReason::LOAD),
      "a seamless travel never holds the loop"
    );
    server.wait(WAIT);
    server.pump().expect("the game runs on");

    for notice in server.take_notices() {
      match notice {
        GameServerNotice::Entering => told.push("entering"),
        GameServerNotice::Entered(_) => told.push("entered"),
        GameServerNotice::Failed { failure, .. } => panic!("{failure}"),
        _ => {}
      }
    }

    assert!(Instant::now() < deadline, "the level was never entered");
  }

  assert_eq!(
    told,
    ["entering", "entered"],
    "the view is told before the loop takes the level"
  );
  assert_eq!(simulation(&server).get_level(), "jupiter");

  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  drop(held);
}

#[test]
fn joins_a_travel_to_a_level_still_preloading_and_moves_seamlessly_once_it_is_read() {
  let mut server: GameServer<ShownParts> = create_played_server_with("preloading-travel", &level_files(), |_| {});
  let host: Arc<GameHost> = Arc::clone(simulation(&server).get_levels().get_host());
  // The test parts keep nothing of a level read, so this stands in for the view's preloaded level holding it.
  let held: GameLevel = GameLevel::open(&host, "jupiter", &create_test_pool(1)).expect("the level opens");

  server.preload("jupiter").expect("a played game preloads");
  server.travel("jupiter").expect("a settled game travels");

  assert!(
    server.take_notices().is_empty(),
    "the travel waits for the preload rather than reading the level a second time"
  );

  let deadline: Instant = Instant::now() + WAIT;
  let mut told: Vec<GameLoadKind> = Vec::new();

  while simulation(&server).get_level() != "jupiter" {
    server.wait(WAIT);
    server.pump().expect("the game runs on");

    for notice in server.take_notices() {
      match notice {
        GameServerNotice::Loading { load, kind, .. } => {
          told.push(kind);
          server.release(load);
        }
        GameServerNotice::Failed { failure, .. } => panic!("{failure}"),
        _ => {}
      }
    }

    assert!(Instant::now() < deadline, "the level was never entered");
  }

  assert_eq!(
    told,
    [GameLoadKind::SeamlessTravel],
    "the preload read, the level is held and the travel seamless"
  );
  drop(held);
}
