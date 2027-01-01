use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_contract::{ItemType, MovementAction, MovementHeading};
use xrf_game_inventory::{InventoryCommand, ItemDefinitions};
use xrf_game_loop::{
  GameLoop, LoopClock, LoopCommandLog, LoopLoggedRestore, LoopObserver, LoopPace, LoopReplay, LoopSession, LoopStepper,
};
use xrf_game_movement::MovementMode;
use xrf_game_objects::{EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry};
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::difficulty_fixtures::{DIFFICULTIES, with_difficulties};
use xrf_game_state::fixtures::fixture_states::{
  NEXT_LEVEL, PRIMARY_SLOT, STEP, create_item, give_travel_graph, next_level, player_control, player_id, press,
  record as fixture_record, run_action, static_data_mut, walking_state, world_command,
};
use xrf_game_state::fixtures::fixture_walks::{
  WALK_TICKS, Walked, begun_commands_at, commands_at, walk, walk_taking, walking_stepper,
};
use xrf_game_state::{
  DifficultyCommand, GameCommand, GameCommandKind, GameCommandSource, GameControl, GameControlCommand, GamePauseReason,
  GameRules, GameState, GameStateDigest, GameStateDigests, GameTimeCommand, GameWorldCommand,
};
use xrf_testing::GeneratedResources;

use crate::fixtures::fixture_saves::save_context;
use crate::save::file::game_save_codec::GameSaveCodec;
use crate::save::file::game_save_round_trip::GameSaveRoundTrip;
use crate::session::record::game_recorded_digest::GameRecordedDigest;
use crate::session::record::game_recorded_level::{GameRecordedCommand, GameRecordedLevel};
use crate::session::record::game_recorder::GameRecorder;
use crate::session::record::game_recording_file::GameRecordingFile;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_recording_line::GameRecordingLine;
use crate::session::record::game_replay::GameReplay;
use crate::session::record::game_replay_check::GameReplayCheck;
use crate::session::record::game_replay_outcome::GameReplayOutcome;
use crate::session::record::game_replay_parted_field::GameReplayPartedField;
use crate::session::record::game_replay_session::GameReplaySession;
use crate::session::record::game_replay_verdict::GameReplayVerdict;

const WAIT: Duration = Duration::from_secs(10);

fn recording_file(name: &str) -> PathBuf {
  GeneratedResources::create_dir(&format!("game/recording-{name}"))
    .expect("the recording's directory is made")
    .join(format!("{name}.jsonl"))
}

fn header() -> GameRecordingHeader {
  GameRecordingHeader {
    version: GameRecordingHeader::VERSION,
    world: String::from("0123456789abcdef"),
    seed: 7,
    rules: GameRules::default(),
    actor: None,
    loadout: None,
    facts: BTreeMap::new(),
    level: None,
    mode: MovementMode::Walk,
    tick_rate: 100,
    fields: Vec::new(),
  }
}

fn recorded_header() -> GameRecordingHeader {
  header().with_opened(
    GameStateDigests::of(0, &walking_state()).list_fields(),
    GameRules::default(),
  )
}

fn save_codec() -> GameSaveCodec {
  GameSaveCodec {
    context: Arc::new(save_context(&walking_state().static_data)),
  }
}

fn recorder(file: &Path) -> GameRecorder {
  GameRecorder::open(
    GameRecordingFile::create(file, &header()).expect("the recording starts"),
    save_codec(),
    &walking_state(),
  )
  .expect("the recording's header is written")
}

fn record_walk(file: &Path) {
  record(file, commands_at);
}

fn record(file: &Path, commands_at: impl Fn(u64) -> Vec<GameCommand>) {
  record_over(file, walking_stepper(), commands_at);
}

fn record_over(
  file: &Path,
  mut stepper: LoopStepper<GameState>,
  commands_at: impl Fn(u64) -> Vec<GameCommand>,
) -> LoopStepper<GameState> {
  let mut recorder: GameRecorder = recorder(file);

  for tick in 0..WALK_TICKS {
    let commands: Vec<GameCommand> = commands_at(tick);

    recorder.on_commands(tick, &commands);
    stepper.step(commands).expect("a step");
    recorder.on_step(&stepper);
  }

  stepper
}

fn step_through(replay: LoopReplay<GameState>, check: &mut GameReplayCheck) {
  step_over(walking_stepper(), replay, check);
}

fn step_over(
  mut stepper: LoopStepper<GameState>,
  mut replay: LoopReplay<GameState>,
  check: &mut GameReplayCheck,
) -> LoopStepper<GameState> {
  for tick in 0..replay.get_end() {
    let commands: Vec<GameCommand> = replay.take_at(tick).collect();

    stepper.step(commands).expect("a step");
    check.on_step(&stepper);
  }

  check.on_replay_end(&stepper);

  stepper
}

struct Lines {
  log: LoopCommandLog<GameCommand>,
  digests: BTreeMap<u64, GameRecordedDigest>,
  fields: Vec<String>,
}

fn read_lines(file: &Path) -> Lines {
  let mut lines: Lines = Lines {
    log: LoopCommandLog::default(),
    digests: BTreeMap::new(),
    fields: Vec::new(),
  };

  for line in xrf_fs::read_to_string(file).expect("the recording reads").lines() {
    match serde_json::from_str::<GameRecordingLine>(line).expect("a recording's line") {
      GameRecordingLine::Header(read) => {
        assert_eq!(read, recorded_header());
        lines.fields = read.fields;
      }
      GameRecordingLine::Command { tick, command } => match GameRecordedLevel::read_command(command) {
        Ok(command) => lines.log.push(tick, command).expect("in order"),
        Err(level) => lines.log.push_awaited(tick, level).expect("in order"),
      },
      GameRecordingLine::Digest { tick, digest, fields } => {
        let recorded: GameRecordedDigest = GameRecordedDigest::read(digest, &fields).expect("the fields read");

        assert_eq!(recorded.fields.len(), lines.fields.len());
        lines.digests.insert(tick, recorded);
      }
      GameRecordingLine::Load { tick, .. } => {
        panic!("the recording loads at tick {tick}, which these sessions never do")
      }
      GameRecordingLine::End { tick } => lines.log.end_at(tick),
    }
  }

  lines
}

/// The saves fall in walking, sprinting, the start of the jump and the flight, so a value missing from the save changes
/// the later digests.
#[test]
fn walks_to_the_same_digests_with_its_state_saved_and_loaded_back_every_70_ticks() {
  let walked: Walked = walk();
  let state: GameState = walking_state();
  let mut round_trip: GameSaveRoundTrip = GameSaveRoundTrip::new(
    70,
    &[Range {
      start: 0,
      end: WALK_TICKS,
    }],
    GameSaveCodec {
      context: Arc::new(save_context(&state.static_data)),
    },
    recording_file("round-trip"),
  );
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);
  let mut digests: Vec<GameStateDigest> = Vec::new();

  for tick in 0..WALK_TICKS {
    stepper.step(commands_at(tick)).expect("a step");
    stepper
      .round_trip(&mut round_trip)
      .expect("each load puts back the state saved");

    if stepper.get_time().tick.is_multiple_of(GameStateDigest::INTERVAL) {
      digests.push(GameStateDigest::of(stepper.get_time().tick, stepper.get_state()));
    }
  }

  assert_eq!(round_trip.count(), 21);
  assert_eq!(digests, walked.digests);
  assert!(stepper.get_state().progress == walked.progress);
  assert!(
    !round_trip.get_kept_path(70).exists(),
    "no save is kept when every load passed"
  );
}

#[test]
fn records_a_walk_to_a_file_and_replays_it_to_every_digest() {
  let file: PathBuf = recording_file("replays");

  record_walk(&file);

  let recorded: Lines = read_lines(&file);
  let replayed: GameReplay = GameReplay::read(&file).expect("the recording reads back");
  let commands: usize = (0..WALK_TICKS).map(|tick| commands_at(tick).len()).sum();

  assert_eq!(*replayed.get_header(), recorded_header());
  assert_eq!(
    GameReplay::read_header(&file).expect("the header reads"),
    recorded_header()
  );
  assert!(recorded_header().fields.len() > 20, "{:?}", recorded_header().fields);
  assert_eq!(replayed.get_end(), WALK_TICKS);
  assert_eq!(recorded.log.len(), commands);
  assert_eq!(recorded.digests.len() as u64, WALK_TICKS / GameStateDigest::INTERVAL);

  let LoopSession { replay, observer, .. } = replayed.into_session(None, &save_codec()).expect("a session").session;
  let replay: LoopReplay<GameState> = replay.expect("a replay's commands");

  assert!(observer.is_some());
  assert_eq!(replay.count_commands(), commands);
  assert_eq!(replay.count_restores(), 0);
  assert_eq!(replay.get_end(), WALK_TICKS);

  // Headings are read back from their text, so this also checks that they keep their exact values.
  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), recorded.fields.clone());

  step_through(replay, &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());
  assert_eq!(
    check.share_verdict().get().cloned(),
    Some(GameReplayVerdict {
      end: WALK_TICKS,
      matched: recorded.digests.len(),
      recorded: recorded.digests.len(),
      parted_at: None,
      parted_fields: Some(Vec::new()),
      is_recorded_again: false,
    })
  );
  assert_eq!(
    check.share_verdict().get().expect("a verdict").get_outcome(),
    GameReplayOutcome::Passed
  );

  // The check has concluded, so a live load back to a recorded tick is not compared.
  let mut live: LoopStepper<GameState> = walking_stepper();

  for _ in 0..WALK_TICKS - 100 {
    live.step(Vec::new()).expect("a step");
  }

  check.on_restore(WALK_TICKS, &live);
  check.on_step(&live);

  assert_eq!(check.get_parted_at(), None);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn records_a_load_with_its_save_and_replays_it_where_it_was_taken() {
  const SAVED_AT: u64 = 600;
  const LOADED_AT: u64 = 900;
  let file: PathBuf = recording_file("loads");
  let codec: GameSaveCodec = save_codec();
  let recorded: GameStateDigest = {
    let mut recorder: GameRecorder = recorder(&file);
    let mut stepper: LoopStepper<GameState> = walking_stepper();
    let mut save: Vec<u8> = Vec::new();
    let mut is_loaded: bool = false;

    while stepper.get_time().tick < WALK_TICKS {
      let tick: u64 = stepper.get_time().tick;

      if tick == SAVED_AT && save.is_empty() {
        save = codec.encode(tick, stepper.get_state(), "Quick save").expect("a save");
      }

      if tick == LOADED_AT && !is_loaded {
        stepper
          .restore(SAVED_AT, |state: &mut GameState| {
            codec.load(SAVED_AT, state, &save).map(|_| ())
          })
          .expect("loaded");
        recorder.on_restore(tick, &stepper);
        is_loaded = true;

        continue;
      }

      let commands: Vec<GameCommand> = commands_at(tick);

      recorder.on_commands(tick, &commands);
      stepper.step(commands).expect("a step");
      recorder.on_step(&stepper);
    }

    GameStateDigest::of(WALK_TICKS, stepper.get_state())
  };
  let read: GameReplay = GameReplay::read(&file).expect("the recording reads back");

  assert_eq!(read.list_spans(), [0..LOADED_AT, SAVED_AT..WALK_TICKS]);
  assert_eq!(read.get_end(), WALK_TICKS);

  let GameReplaySession { session, verdict } = read.into_session(None, &codec).expect("a session");
  let LoopSession { replay, observer, .. } = session;
  let mut replay: LoopReplay<GameState> = replay.expect("a replay");
  let mut observer: Box<dyn LoopObserver<GameState>> = observer.expect("its check");
  let mut stepper: LoopStepper<GameState> = walking_stepper();

  assert_eq!(replay.count_restores(), 1);

  // As on the loop's thread, a recorded load is restored before the tick's commands.
  loop {
    let tick: u64 = stepper.get_time().tick;

    while let Some(LoopLoggedRestore { tick: to, load }) = replay.take_restore(tick) {
      stepper.restore(to, load).expect("the replayed load");
      observer.on_restore(tick, &stepper);
    }

    let tick: u64 = stepper.get_time().tick;

    if replay.is_ended(tick) {
      break;
    }

    let commands: Vec<GameCommand> = replay.take_at(tick).collect();

    observer.on_commands(tick, &commands);
    stepper.step(commands).expect("a step");
    observer.on_step(&stepper);
  }

  observer.on_replay_end(&stepper);

  let digests: usize =
    (LOADED_AT / GameStateDigest::INTERVAL + (WALK_TICKS - SAVED_AT) / GameStateDigest::INTERVAL) as usize;

  assert_eq!(
    verdict.get().cloned(),
    Some(GameReplayVerdict {
      end: WALK_TICKS,
      matched: digests,
      recorded: digests,
      parted_at: None,
      parted_fields: Some(Vec::new()),
      is_recorded_again: false,
    })
  );
  assert_eq!(GameStateDigest::of(WALK_TICKS, stepper.get_state()), recorded);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn a_recording_stopped_right_after_a_load_replays_on_the_loop_to_a_verdict_at_the_load() {
  const SAVED_AT: u64 = 50;
  const LOADED_AT: u64 = 2 * GameStateDigest::INTERVAL;
  let file: PathBuf = recording_file("stopped-after-load");
  let codec: GameSaveCodec = save_codec();

  {
    let mut recorder: GameRecorder = recorder(&file);
    let mut stepper: LoopStepper<GameState> = walking_stepper();
    let mut save: Vec<u8> = Vec::new();

    for tick in 0..LOADED_AT {
      if tick == SAVED_AT {
        save = codec.encode(tick, stepper.get_state(), "Quick save").expect("a save");
      }

      let commands: Vec<GameCommand> = begun_commands_at(tick);

      recorder.on_commands(tick, &commands);
      stepper.step(commands).expect("a step");
      recorder.on_step(&stepper);
    }

    stepper
      .restore(SAVED_AT, |state: &mut GameState| {
        codec.load(SAVED_AT, state, &save).map(|_| ())
      })
      .expect("loaded");
    recorder.on_restore(LOADED_AT, &stepper);
  }

  let GameReplaySession { session, verdict } = GameReplay::read(&file)
    .expect("the recording reads back")
    .into_session(None, &codec)
    .expect("a session");
  let game_loop: GameLoop<GameState> = GameLoop::start(
    walking_stepper(),
    LoopClock::new(Instant::now(), 1_000),
    LoopSession {
      is_fast_forward: true,
      ..session
    },
  )
  .expect("the loop starts");
  let deadline: Instant = Instant::now() + WAIT;

  while game_loop.is_replaying() {
    assert!(Instant::now() < deadline, "the replay never ended");
    std::thread::sleep(Duration::from_millis(1));
  }

  assert_eq!(
    verdict.get().cloned(),
    Some(GameReplayVerdict {
      end: SAVED_AT,
      matched: 2,
      recorded: 2,
      parted_at: None,
      parted_fields: Some(Vec::new()),
      is_recorded_again: false,
    })
  );

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn records_a_session_from_a_save_with_the_state_it_started_from_and_replays_it_from_there() {
  const SAVED_AT: u64 = 300;
  let file: PathBuf = recording_file("from-save");
  let codec: GameSaveCodec = save_codec();
  let save: Vec<u8> = {
    let mut stepper: LoopStepper<GameState> = walking_stepper();

    while stepper.get_time().tick < SAVED_AT {
      let tick: u64 = stepper.get_time().tick;

      stepper.step(commands_at(tick)).expect("a step");
    }

    codec
      .encode(SAVED_AT, stepper.get_state(), "Quick save")
      .expect("a save")
  };
  // A session from a save starts as a new game, and the save is loaded before the first step.
  let open = || {
    let mut stepper: LoopStepper<GameState> = walking_stepper();

    stepper
      .restore(SAVED_AT, |state: &mut GameState| {
        codec.load(SAVED_AT, state, &save).map(|_| ())
      })
      .expect("the save loads");

    stepper
  };
  let recorded: GameStateDigest = {
    let mut recorder: GameRecorder = recorder(&file);
    let mut stepper: LoopStepper<GameState> = open();

    recorder.record_start(SAVED_AT, stepper.get_state());

    while stepper.get_time().tick < WALK_TICKS {
      let tick: u64 = stepper.get_time().tick;
      let commands: Vec<GameCommand> = commands_at(tick);

      recorder.on_commands(tick, &commands);
      stepper.step(commands).expect("a step");
      recorder.on_step(&stepper);
    }

    GameStateDigest::of(WALK_TICKS, stepper.get_state())
  };
  let mut read: GameReplay = GameReplay::read(&file).expect("the recording reads back");

  assert_eq!(read.get_start(), SAVED_AT);
  assert_eq!(
    read.list_spans(),
    [Range {
      start: SAVED_AT,
      end: WALK_TICKS
    }]
  );
  assert!(
    GameReplay::read(&file)
      .expect("the recording reads back")
      .into_session(None, &codec)
      .is_err(),
    "a replay from a save opens from it, never from a new game"
  );

  let started: Vec<u8> = read.take_saved().expect("the save it started from");
  let GameReplaySession { session, verdict } = read.into_session(None, &codec).expect("a session");
  let LoopSession { replay, observer, .. } = session;
  let mut replay: LoopReplay<GameState> = replay.expect("a replay");
  let mut observer: Box<dyn LoopObserver<GameState>> = observer.expect("its check");
  let mut stepper: LoopStepper<GameState> = walking_stepper();

  stepper
    .restore(SAVED_AT, |state: &mut GameState| {
      codec.load(SAVED_AT, state, &started).map(|_| ())
    })
    .expect("the save it started from loads");
  assert_eq!(replay.count_restores(), 0);

  while !replay.is_ended(stepper.get_time().tick) {
    let tick: u64 = stepper.get_time().tick;
    let commands: Vec<GameCommand> = replay.take_at(tick).collect();

    observer.on_commands(tick, &commands);
    stepper.step(commands).expect("a step");
    observer.on_step(&stepper);
  }

  observer.on_replay_end(&stepper);

  let digests: usize = (WALK_TICKS / GameStateDigest::INTERVAL - SAVED_AT / GameStateDigest::INTERVAL) as usize;

  assert_eq!(
    verdict.get().cloned(),
    Some(GameReplayVerdict {
      end: WALK_TICKS,
      matched: digests,
      recorded: digests,
      parted_at: None,
      parted_fields: Some(Vec::new()),
      is_recorded_again: false,
    })
  );
  assert_eq!(GameStateDigest::of(WALK_TICKS, stepper.get_state()), recorded);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn records_a_level_change_by_name_and_replays_it_on_the_level_supplied_at_its_tick() {
  const ENTERED_AT: u64 = 120;
  const LEVEL_TICKS: u64 = 300;
  let file: PathBuf = recording_file("levels");
  let create = || {
    let mut state: GameState = walking_state();

    give_travel_graph(&mut state);

    LoopStepper::new(STEP, state)
  };
  let enter_next_level = || {
    world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      None,
    ))))
  };
  let commands_at = |tick: u64| -> Vec<GameCommand> {
    if tick == ENTERED_AT {
      vec![enter_next_level()]
    } else {
      commands_at(tick)
    }
  };

  {
    let mut recorder: GameRecorder = recorder(&file);
    let mut stepper: LoopStepper<GameState> = create();

    for tick in 0..LEVEL_TICKS {
      let commands: Vec<GameCommand> = commands_at(tick);

      recorder.on_commands(tick, &commands);
      stepper.step(commands).expect("a step");
      recorder.on_step(&stepper);
    }

    assert_eq!(stepper.get_state().level.graph_level, Some(*NEXT_LEVEL));
  }

  // The level is recorded by name, and the replay requests it at the tick that enters it.
  let text: String = xrf_fs::read_to_string(&file).expect("the recording reads");

  assert!(text.contains(r#"{"replace_level":{"level":"hilltop"}}"#), "{text}");

  let LoopSession { replay, .. } = GameReplay::read(&file)
    .expect("the recording reads back")
    .into_session(None, &save_codec())
    .expect("a session")
    .session;
  let mut log: LoopReplay<GameState> = replay.expect("a replay's commands");
  let mut check: GameReplayCheck = GameReplayCheck::new(read_lines(&file).digests, recorded_header().fields);
  let mut replayed: LoopStepper<GameState> = create();

  for tick in 0..log.get_end() {
    let mut commands: Vec<GameCommand> = log.take_at(tick).collect();
    let awaited: Option<String> = log.take_awaited(tick);

    assert_eq!(awaited.as_deref(), (tick == ENTERED_AT).then_some("hilltop"));

    if awaited.is_some() {
      commands.push(enter_next_level());
      commands.extend(log.take_at(tick));
    }

    replayed.step(commands).expect("a step");
    check.compare(replayed.get_time().tick, replayed.get_state());
  }

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched() as u64, LEVEL_TICKS / GameStateDigest::INTERVAL);
  assert_eq!(replayed.get_state().level.entered, 1);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn records_a_replay_again_line_for_line_to_its_end() {
  const PLAYED_ON: u64 = 150;
  let file: PathBuf = recording_file("again-source");
  let again: PathBuf = recording_file("again");

  record_walk(&file);

  let recorder: GameRecorder = recorder(&again);
  let LoopSession { replay, observer, .. } = GameReplay::read(&file)
    .expect("the recording reads back")
    .into_session(Some(recorder), &save_codec())
    .expect("a session")
    .session;
  let mut log: LoopReplay<GameState> = replay.expect("a replay's commands");
  let mut observer: Box<dyn LoopObserver<GameState>> = observer.expect("an observer");
  let mut stepper: LoopStepper<GameState> = walking_stepper();

  // After the replay's end the game plays on live, and the new recording leaves that out.
  for tick in 0..WALK_TICKS + PLAYED_ON {
    let commands: Vec<GameCommand> = if tick < log.get_end() {
      log.take_at(tick).collect()
    } else {
      vec![press(MovementAction::Left, tick % 2 == 0)]
    };

    observer.on_commands(tick, &commands);
    stepper.step(commands).expect("a step");
    observer.on_step(&stepper);

    if stepper.get_time().tick == log.get_end() {
      observer.on_replay_end(&stepper);
    }
  }

  // The recorder is still alive, so the recording ended at its tick and not on drop.
  assert_eq!(
    xrf_fs::read_to_string(&again).expect("the recording again reads"),
    xrf_fs::read_to_string(&file).expect("the recording reads")
  );

  drop(observer);
  xrf_fs::remove_file(&file).expect("the recording is removed");
  xrf_fs::remove_file(&again).expect("the recording again is removed");
}

#[test]
fn says_where_a_replay_parted_from_its_recording_and_since_when_each_field_did() {
  let file: PathBuf = recording_file("parts");

  record_walk(&file);

  let recorded: Lines = read_lines(&file);
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  // The recording has neither the turn at tick 320 nor the faster clock from tick 520.
  for tick in 0..WALK_TICKS {
    for command in commands_at(tick) {
      log.push(tick, command).expect("in order");
    }

    if tick == 320 {
      log
        .push(
          tick,
          player_control(GameControl::Face(MovementHeading { yaw: 2.0, pitch: 0.0 })),
        )
        .expect("in order");
    }

    if tick == 520 {
      log
        .push(
          tick,
          world_command(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: 60.0 })),
        )
        .expect("in order");
    }
  }

  log.end_at(WALK_TICKS);

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests, recorded.fields);

  step_through(log.into(), &mut check);

  // The three digests before the turn match, and the first after it does not.
  assert_eq!(check.get_parted_at(), Some(400));
  assert_eq!(check.count_matched(), 3);

  // Recorded again, a mismatch is expected, so the replay passes.
  let verdict: GameReplayVerdict = check.share_verdict().get().expect("a verdict").clone();

  // The walk sets its heading again at tick 350, so by the next digest the turn shows only in the player's position:
  // its record, mover, body and firearm holder. The clock is found at the first digest after its change, although the
  // replay had already parted.
  assert_eq!(
    verdict.parted_fields,
    Some(
      [
        ("world.objects.records", 400),
        ("world.stores.movers", 400),
        ("world.stores.character_bodies", 400),
        ("world.stores.weapons", 400),
        ("world.stores.attributes", 600),
        ("progress.time.clock", 600),
        ("progress.time.elapsed", 600),
        ("world.stores.stamina", 800),
      ]
      .map(|(path, tick)| GameReplayPartedField {
        path: String::from(path),
        tick,
      })
      .to_vec()
    )
  );
  assert!(
    verdict.to_string().ends_with(
      "the state parting by tick 400 in world.objects.records, world.stores.movers, world.stores.character_bodies, \
         world.stores.weapons; by tick 600 in world.stores.attributes, progress.time.clock, progress.time.elapsed; \
         by tick 800 in world.stores.stamina"
    ),
    "{verdict}"
  );
  assert_eq!(verdict.get_outcome(), GameReplayOutcome::Parted);
  assert_eq!(
    GameReplayVerdict {
      is_recorded_again: true,
      ..verdict
    }
    .get_outcome(),
    GameReplayOutcome::Passed
  );

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn replays_a_recording_naming_no_fields_and_says_its_parting_names_none() {
  let file: PathBuf = recording_file("fieldless-source");
  let fieldless: PathBuf = recording_file("fieldless");

  record_walk(&file);

  let lines: Vec<String> = xrf_fs::read_to_string(&file)
    .expect("the recording reads")
    .lines()
    .map(
      |line| match serde_json::from_str::<GameRecordingLine>(line).expect("a recording's line") {
        GameRecordingLine::Header(read) => GameRecordingLine::Header(GameRecordingHeader {
          fields: Vec::new(),
          ..read
        }),
        GameRecordingLine::Digest { tick, digest, .. } => GameRecordingLine::Digest {
          tick,
          digest,
          fields: String::new(),
        },
        other => other,
      },
    )
    .map(|line| serde_json::to_string(&line).expect("the line writes"))
    .collect();

  xrf_fs::write(&fieldless, lines.join("\n") + "\n").expect("the copy is written");

  let text: String = xrf_fs::read_to_string(&fieldless).expect("the copy reads");
  let replay: GameReplay = GameReplay::read(&fieldless).expect("the copy reads back");
  let digests: BTreeMap<u64, GameRecordedDigest> = read_lines(&file)
    .digests
    .into_iter()
    .map(|(tick, digest)| {
      (
        tick,
        GameRecordedDigest {
          fields: Vec::new(),
          ..digest
        },
      )
    })
    .collect();
  let mut followed: GameReplayCheck = GameReplayCheck::new(digests.clone(), Vec::new());
  let mut parted: GameReplayCheck = GameReplayCheck::new(digests, Vec::new());
  let mut turned: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  assert!(!text.contains("\"fields\""), "{text}");
  assert!(replay.get_header().fields.is_empty());

  for tick in 0..WALK_TICKS {
    for command in commands_at(tick) {
      turned.push(tick, command).expect("in order");
    }

    if tick == 320 {
      turned
        .push(
          tick,
          player_control(GameControl::Face(MovementHeading { yaw: 2.0, pitch: 0.0 })),
        )
        .expect("in order");
    }
  }

  turned.end_at(WALK_TICKS);
  step_through(read_lines(&file).log.into(), &mut followed);
  step_through(turned.into(), &mut parted);

  let verdict: GameReplayVerdict = parted.share_verdict().get().expect("a verdict").clone();

  assert_eq!(followed.get_parted_at(), None);
  assert_eq!(verdict.parted_at, Some(400));
  assert_eq!(verdict.parted_fields, None);
  assert!(
    verdict.to_string().ends_with("; the recording names no fields"),
    "{verdict}"
  );

  xrf_fs::remove_file(&file).expect("the recording is removed");
  xrf_fs::remove_file(&fieldless).expect("the copy is removed");
}

fn timed_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);

  match tick {
    300 => commands.push(world_command(GameWorldCommand::Time(GameTimeCommand::SetFactor {
      factor: 60.0,
    }))),
    800 => commands.push(world_command(GameWorldCommand::Time(GameTimeCommand::AdvanceTo {
      time_of_day: 22 * 60 * 60 * 1000,
    }))),
    _ => {}
  }

  commands
}

#[test]
fn records_the_time_set_and_moved_on_and_replays_it_to_every_digest() {
  let timed: PathBuf = recording_file("timed");
  let plain: PathBuf = recording_file("untimed");

  record(&timed, timed_walk_at);
  record_walk(&plain);

  let recorded: Lines = read_lines(&timed);
  let untimed: Lines = read_lines(&plain);
  let times: Vec<GameTimeCommand> = xrf_fs::read_to_string(&timed)
    .expect("the recording reads")
    .lines()
    .filter_map(
      |line| match serde_json::from_str::<GameRecordingLine>(line).expect("a line") {
        GameRecordingLine::Command {
          command:
            GameRecordedCommand {
              kind: GameCommandKind::World(GameWorldCommand::Time(command)),
              ..
            },
          ..
        } => Some(command),
        _ => None,
      },
    )
    .collect();

  assert_eq!(
    times,
    vec![
      GameTimeCommand::SetFactor { factor: 60.0 },
      GameTimeCommand::AdvanceTo {
        time_of_day: 22 * 60 * 60 * 1000
      },
    ]
  );
  assert_eq!(recorded.digests.get(&300), untimed.digests.get(&300));
  assert_ne!(recorded.digests.get(&400), untimed.digests.get(&400));

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());

  xrf_fs::remove_file(&timed).expect("the recording is removed");
  xrf_fs::remove_file(&plain).expect("the recording is removed");
}

fn difficult_stepper() -> LoopStepper<GameState> {
  LoopStepper::new(STEP, with_difficulties(walking_state(), DIFFICULTIES))
}

fn harder_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);
  let difficulty: String = String::from("my_mod.survival");

  match tick {
    300 => commands.push(world_command(GameWorldCommand::ChangeDifficulty(
      DifficultyCommand::SetPreset {
        difficulty,
        preset: String::from("hard"),
      },
    ))),
    800 => commands.push(world_command(GameWorldCommand::ChangeDifficulty(
      DifficultyCommand::SetValue {
        difficulty,
        path: String::from("damage_dealt"),
        value: String::from("0.65"),
      },
    ))),
    _ => {}
  }

  commands
}

#[test]
fn records_changes_of_a_difficulty_and_replays_them_to_every_digest_and_value() {
  let file: PathBuf = recording_file("harder");
  let played: LoopStepper<GameState> = record_over(&file, difficult_stepper(), harder_walk_at);
  let recorded: Lines = read_lines(&file);
  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), recorded.fields.clone());
  let replayed: LoopStepper<GameState> = step_over(difficult_stepper(), recorded.log.into(), &mut check);

  assert_eq!(played.get_state().difficulty.damage_dealt, 0.65);
  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());
  assert_eq!(replayed.get_state().rules, played.get_state().rules);
  assert_eq!(replayed.get_state().difficulty, played.get_state().difficulty);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

fn refused_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);

  if tick == 300 {
    commands.push(world_command(GameWorldCommand::Time(GameTimeCommand::SetFactor {
      factor: 0.0,
    })));
  }

  commands
}

#[test]
fn records_a_refused_command_and_replays_it_to_the_digests_of_the_walk_without_it() {
  let refused: PathBuf = recording_file("refused");
  let plain: PathBuf = recording_file("unrefused");

  record(&refused, refused_walk_at);
  record_walk(&plain);

  let recorded: Lines = read_lines(&refused);
  let walked: Lines = read_lines(&plain);

  // A refused command is recorded like any other, but changes nothing.
  assert_eq!(recorded.log.len(), walked.log.len() + 1);
  assert!(
    xrf_fs::read_to_string(&refused)
      .expect("the recording reads")
      .lines()
      .any(
        |line| match serde_json::from_str::<GameRecordingLine>(line).expect("a line") {
          GameRecordingLine::Command {
            tick,
            command:
              GameRecordedCommand {
                kind: GameCommandKind::World(GameWorldCommand::Time(command)),
                ..
              },
          } => tick == 300 && command == GameTimeCommand::SetFactor { factor: 0.0 },
          _ => false,
        }
      )
  );
  assert_eq!(recorded.digests, walked.digests);

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());

  xrf_fs::remove_file(&refused).expect("the recording is removed");
  xrf_fs::remove_file(&plain).expect("the recording is removed");
}

fn used_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);

  if tick == 300 {
    commands.push(player_control(GameControl::Use));
  }

  commands
}

#[test]
fn records_a_use_and_replays_it_to_the_digests_of_the_walk_without_it() {
  let used: PathBuf = recording_file("used");
  let plain: PathBuf = recording_file("unused");

  record(&used, used_walk_at);
  record_walk(&plain);

  let recorded: Lines = read_lines(&used);
  let walked: Lines = read_lines(&plain);

  // The use is recorded as the key press, not as its target; with no target it changes nothing.
  assert_eq!(recorded.log.len(), walked.log.len() + 1);
  assert!(
    xrf_fs::read_to_string(&used)
      .expect("the recording reads")
      .lines()
      .any(
        |line| match serde_json::from_str::<GameRecordingLine>(line).expect("a line") {
          GameRecordingLine::Command {
            tick,
            command:
              GameRecordedCommand {
                source: GameCommandSource::Player,
                kind:
                  GameCommandKind::Control(GameControlCommand {
                    creature,
                    control: GameControl::Use,
                  }),
              },
          } => tick == 300 && creature == player_id().get_raw(),
          _ => false,
        }
      )
  );
  assert_eq!(recorded.digests, walked.digests);

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());

  xrf_fs::remove_file(&used).expect("the recording is removed");
  xrf_fs::remove_file(&plain).expect("the recording is removed");
}

const RIFLE: &str = "wpn_test";

fn armed_state() -> GameState {
  let mut state: GameState = walking_state();
  let data = static_data_mut(&mut state);

  data.items = Arc::new(ItemDefinitions::new(
    [(EntityName::new(RIFLE), create_item(ItemType::Firearm, PRIMARY_SLOT))],
    &AttributeRegistry::default(),
  ));
  data.facts = read_definitions(&format!(
    "[entity.{RIFLE}]\nitem = {RIFLE}\n[item.{RIFLE}]\ntype = miscellaneous\nweight = 1\ncost = 1\n"
  ))
  .facts;

  state
}

fn armed_stepper() -> LoopStepper<GameState> {
  LoopStepper::new(STEP, armed_state())
}

fn dropping_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);
  let inventory = |command: InventoryCommand| player_control(GameControl::Inventory(command));

  match tick {
    100 => commands.push(run_action("give_item", Some(player_id()), &[("item", RIFLE)])),
    200 => commands.push(inventory(InventoryCommand::Activate { slots: Vec::new() })),
    300 => commands.extend([
      inventory(InventoryCommand::Activate {
        slots: vec![String::from(PRIMARY_SLOT)],
      }),
      inventory(InventoryCommand::DropActive),
    ]),
    _ => {}
  }

  commands
}

#[test]
fn records_a_drop_of_the_hand_and_replays_it_to_every_digest_with_the_item_let_go() {
  let file: PathBuf = recording_file("dropped");
  let count_held = |stepper: &LoopStepper<GameState>| stepper.get_state().world.objects.get_children(player_id()).len();
  let kept: LoopStepper<GameState> = record_over(&file, armed_stepper(), |tick| {
    let mut commands: Vec<GameCommand> = dropping_walk_at(tick);

    commands.retain(|command| {
      !matches!(
        command,
        GameCommand {
          kind: GameCommandKind::Control(GameControlCommand {
            control: GameControl::Inventory(InventoryCommand::DropActive),
            ..
          }),
          ..
        }
      )
    });
    commands
  });

  assert_eq!(count_held(&kept), 1, "the rifle is held where nothing drops it");

  let dropped: LoopStepper<GameState> = record_over(&file, armed_stepper(), dropping_walk_at);

  assert_eq!(count_held(&dropped), 0);

  let recorded: Lines = read_lines(&file);
  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), recorded.fields.clone());
  let replayed: LoopStepper<GameState> = step_over(armed_stepper(), recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());
  assert_eq!(count_held(&replayed), 0);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

struct BoxedGame {
  stepper: LoopStepper<GameState>,
  holder: ObjectId,
  boxed: ObjectId,
  carried: ObjectId,
}

fn boxed_game() -> BoxedGame {
  let mut state: GameState = armed_state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let standing: ObjectPlace = objects.get_place(player_id()).expect("the player stands somewhere");
  let mut create = |entity: &str| -> ObjectId {
    let made: ObjectRecord = ObjectRecord {
      entity: EntityName::new(entity),
      ..fixture_record(String::from(entity), entity, standing.position)
    };

    objects.create(made, standing.level).expect("an id")
  };
  let holder: ObjectId = create("inventory_box");
  let (boxed, carried) = (create(RIFLE), create(RIFLE));

  objects.set_creature(player_id(), ObjectCreature { health: 1.0 });
  objects.set_box(holder, ObjectBox::default());
  objects.transfer(boxed, Some(holder), 0);
  objects.transfer(carried, Some(player_id()), 0);

  BoxedGame {
    stepper: LoopStepper::new(STEP, state),
    holder,
    boxed,
    carried,
  }
}

#[test]
fn records_a_take_all_and_replays_it_to_every_digest_with_an_item_put_in_meanwhile() {
  let file: PathBuf = recording_file("taken-all");
  let BoxedGame {
    stepper,
    holder,
    boxed,
    carried,
  } = boxed_game();
  let list_held = |stepper: &LoopStepper<GameState>, id: ObjectId| -> Vec<ObjectId> {
    stepper.get_state().world.objects.get_children(id).to_vec()
  };
  let searching_walk_at = |tick: u64| -> Vec<GameCommand> {
    let mut commands: Vec<GameCommand> = commands_at(tick);
    let inventory = |command: InventoryCommand| player_control(GameControl::Inventory(command));

    match tick {
      20 => commands.push(inventory(InventoryCommand::Put {
        holder: holder.get_raw(),
        item: carried.get_raw(),
      })),
      30 => commands.push(inventory(InventoryCommand::TakeAll {
        holder: holder.get_raw(),
      })),
      _ => {}
    }

    commands
  };
  let recorded: LoopStepper<GameState> = record_over(&file, stepper, searching_walk_at);

  assert_eq!(list_held(&recorded, player_id()), [boxed, carried]);
  assert!(list_held(&recorded, holder).is_empty());

  let lines: Lines = read_lines(&file);
  let mut check: GameReplayCheck = GameReplayCheck::new(lines.digests.clone(), lines.fields.clone());
  let replayed: LoopStepper<GameState> = step_over(boxed_game().stepper, lines.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), lines.digests.len());
  assert_eq!(list_held(&replayed, player_id()), [boxed, carried]);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

fn step_paused(game_loop: &GameLoop<GameState>, ticks: u64) {
  let until: u64 = game_loop
    .step(GamePauseReason::DEVELOPER, ticks)
    .recv_timeout(WAIT)
    .expect("the loop takes the step")
    .until;
  let deadline: Instant = Instant::now() + WAIT;

  while game_loop.get_snapshots().get_pace()
    != (LoopPace::Paused {
      tick: until,
      holds: vec![GamePauseReason::DEVELOPER],
    })
  {
    assert!(Instant::now() < deadline, "the step never ended at tick {until}");
    std::thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn a_walk_paused_and_stepped_while_recorded_replays_to_the_digests_of_one_walked_straight() {
  let file: PathBuf = recording_file("stepped");
  let straight: Walked = walk_taking(begun_commands_at);

  {
    // A fast clock shortens the test; no step reads the rate.
    let clock: LoopClock = LoopClock::new(Instant::now(), 1_000);
    let game_loop: GameLoop<GameState> = GameLoop::start(
      walking_stepper(),
      clock,
      LoopSession {
        observer: Some(Box::new(recorder(&file))),
        paused_by: Some(GamePauseReason::DEVELOPER),
        ..LoopSession::default()
      },
    )
    .expect("the loop starts");
    // The loop is held after the first tick of the new game.
    let mut at: u64 = 1;

    for tick in (1..WALK_TICKS).filter(|tick| !begun_commands_at(*tick).is_empty()) {
      if tick > at {
        step_paused(&game_loop, tick - at);
        at = tick;
      }

      for command in begun_commands_at(tick) {
        game_loop.send(command).expect("a paused loop takes a command");
      }
    }

    step_paused(&game_loop, WALK_TICKS - at);
    // Dropping the loop stops it, and its recorder writes the end tick.
  }

  let recorded: Lines = read_lines(&file);
  let straight_digests: Vec<String> = straight.digests.iter().map(ToString::to_string).collect();

  assert_eq!(recorded.log.get_end(), WALK_TICKS);
  assert_eq!(
    recorded
      .digests
      .values()
      .map(|digest| digest.whole.clone())
      .collect::<Vec<String>>(),
    straight_digests
  );

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), straight_digests.len());

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn refuses_a_recording_cut_off_before_the_save_it_starts_from() {
  let file: PathBuf = recording_file("cut-off");
  let line: String = serde_json::to_string(&GameRecordingLine::Header(GameRecordingHeader {
    level: Some(String::from("hilltop")),
    ..header()
  }))
  .expect("a line");

  xrf_fs::write(&file, line).expect("a file");

  let refusal: String = GameReplay::read(&file)
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains("starts from a save made on the level 'hilltop', and holds no save"),
    "{refusal}"
  );

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

#[test]
fn refuses_a_recording_of_another_format_saying_why_or_without_a_header() {
  let other: PathBuf = recording_file("other-format");
  let headless: PathBuf = recording_file("headless");
  let line = |line: &GameRecordingLine| serde_json::to_string(line).expect("a line");

  xrf_fs::write(
    &other,
    line(&GameRecordingLine::Header(GameRecordingHeader {
      version: GameRecordingHeader::VERSION + 1,
      ..header()
    })),
  )
  .expect("a file");
  xrf_fs::write(
    &headless,
    line(&GameRecordingLine::Command {
      tick: 0,
      command: world_command(GameWorldCommand::Noclip),
    }),
  )
  .expect("a file");

  let refusal: String = GameReplay::read(&other)
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains("the recording is of format 2, and this build replays format 1"),
    "{refusal}"
  );
  assert!(GameReplay::read_header(&headless).is_err());
  assert!(GameReplay::read(&recording_file("missing")).is_err());

  xrf_fs::remove_file(&other).expect("the recording is removed");
  xrf_fs::remove_file(&headless).expect("the recording is removed");
}
