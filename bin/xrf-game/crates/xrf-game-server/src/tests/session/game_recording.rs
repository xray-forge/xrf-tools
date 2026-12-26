use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use uuid::{Uuid, uuid};
use xrf_collections::BTreeMap;
use xrf_game_contract::{MovementAction, MovementHeading};
use xrf_game_inventory::{InventoryCommand, InventoryConfig, ItemDefinition, ItemDefinitions};
use xrf_game_loop::{
  GameLoop, LoopClock, LoopCommandLog, LoopLoggedRestore, LoopObserver, LoopPace, LoopReplay, LoopSession, LoopStepper,
};
use xrf_game_movement::MovementMode;
use xrf_game_objects::{ObjectBox, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry};
use xrf_game_state::fixtures::fixture_states::{
  NEXT_LEVEL, STEP, give_travel_graph, next_level, player_control, player_id, press, record as fixture_record,
  static_data_mut, walking_state,
};
use xrf_game_state::fixtures::fixture_walks::{
  WALK_TICKS, Walked, begun_commands_at, commands_at, walk, walk_taking, walking_stepper,
};
use xrf_game_state::{
  GameCommand, GameControl, GameControlCommand, GamePauseReason, GameRules, GameState, GameStateDigest,
  GameStateDigests, GameTimeCommand, GameWorldCommand,
};
use xrf_spawn::ClsId;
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

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// GUID of the spawn the recorded walk names.
const SPAWN_GUID: Uuid = uuid!("78e55023-10b1-426f-9247-bb680e5fe0b7");

/// Returns a recording file unique to the test and run, in an emptied directory of its own.
fn recording_file(name: &str) -> PathBuf {
  GeneratedResources::create_dir(&format!("game/recording-{name}"))
    .expect("the recording's directory is made")
    .join(format!("{name}.jsonl"))
}

fn header() -> GameRecordingHeader {
  GameRecordingHeader {
    version: GameRecordingHeader::VERSION,
    spawn: String::from("all"),
    spawn_guid: SPAWN_GUID,
    seed: 7,
    rules: GameRules::default(),
    mode: MovementMode::Walk,
    tick_rate: 100,
    fields: Vec::new(),
  }
}

/// Returns the header a recording of the walk writes: [`header`], naming the fields every state names and the default
/// rules the walk plays by.
fn recorded_header() -> GameRecordingHeader {
  header().with_opened(
    GameStateDigests::of(0, &walking_state()).list_fields(),
    GameRules::default(),
  )
}

/// Creates the codec a walking state's session saves with, as a recorder keeps its loads.
fn save_codec() -> GameSaveCodec {
  GameSaveCodec {
    context: Arc::new(save_context(&walking_state().static_data)),
  }
}

/// Creates a recorder of the walk to `file`, starting as [`header`] says and naming the fields every state names,
/// keeping its loads as a walking state saves.
fn recorder(file: &Path) -> GameRecorder {
  GameRecorder::open(
    GameRecordingFile::create(file, &header()).expect("the recording starts"),
    save_codec(),
    &walking_state(),
  )
  .expect("the recording's header is written")
}

/// Records the walk to `file` as the loop thread would: commands seen, tick stepped, step seen.
fn record_walk(file: &Path) {
  record(file, commands_at);
}

/// Records to `file` a session taking `commands_at` commands per tick, as the loop thread would.
fn record(file: &Path, commands_at: impl Fn(u64) -> Vec<GameCommand>) {
  record_over(file, walking_stepper(), commands_at);
}

/// Records to `file` the session `stepper` steps taking `commands_at` commands per tick, returning it at its end.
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

/// Steps a new game through `log` to its end, comparing each tick with `check`.
fn step_through(replay: LoopReplay<GameState>, check: &mut GameReplayCheck) {
  step_over(walking_stepper(), replay, check);
}

/// Steps `stepper` through `replay` to its end, comparing each tick with `check`, returning it there.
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

  stepper
}

/// Recording file contents, read a line at a time.
struct Lines {
  log: LoopCommandLog<GameCommand>,
  digests: BTreeMap<u64, GameRecordedDigest>,
  /// The fields the header names.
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

/// Heavy tripwire, after Factorio's save-load tests: the walk with its state saved as a file and loaded back in place
/// every 70 ticks, walking, sprinting, at the jump's start and in flight, steps to the same digests and progress as the
/// walk never loaded, so a save keeps whatever the steps after it read.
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

  // The file holds every command at its tick, a digest each interval, and where the session stopped.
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

  // Stepped again from a new game through the file's own lines, headings as their text reads back, the state follows
  // the recording digest for digest.
  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), WALK_TICKS, recorded.fields.clone());

  step_through(replay, &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());
  // At the recording's end the verdict is handed to whoever shares it: passed.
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

  // Concluded, the check compares nothing more: a live load back to a recorded tick and play of the player's own
  // part from no digest.
  let mut live: LoopStepper<GameState> = walking_stepper();

  for _ in 0..WALK_TICKS - 100 {
    live.step(Vec::new()).expect("a step");
  }

  check.on_restore(WALK_TICKS, &live);
  check.on_step(&live);

  assert_eq!(check.get_parted_at(), None);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

/// A quick-load of the recorded walk is kept with the state it put in place, and its replay takes it where it was
/// taken and follows the recording digest for digest on both sides of it, as `replay` steps a recorded session that
/// saved and loaded.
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

  // Driven as the loop thread drives it: a load the recording took is put in place before the tick's commands.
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

/// A session opened from a save is recorded with the state it started from, and its replay opens from that state and
/// follows the recording digest for digest, as `load <save> --record` and then `replay` do.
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
  // Opened as a session from a save is: a new game, the save loaded in place before its first step.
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
    GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(NEXT_LEVEL),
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

    assert_eq!(stepper.get_state().level.graph_level, Some(NEXT_LEVEL));
  }

  // Kept by the level's name, which the replay asks for at the tick that enters it.
  let text: String = xrf_fs::read_to_string(&file).expect("the recording reads");

  assert!(text.contains(r#"{"replace_level":{"level":"hilltop"}}"#), "{text}");

  let LoopSession { replay, .. } = GameReplay::read(&file)
    .expect("the recording reads back")
    .into_session(None, &save_codec())
    .expect("a session")
    .session;
  let mut log: LoopReplay<GameState> = replay.expect("a replay's commands");
  let mut check: GameReplayCheck =
    GameReplayCheck::new(read_lines(&file).digests, LEVEL_TICKS, recorded_header().fields);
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

  // Through the level change and after it, digest for digest.
  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched() as u64, LEVEL_TICKS / GameStateDigest::INTERVAL);
  assert_eq!(replayed.get_state().level.entered, 1);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

/// A replay recorded again, as `replay` with `--record` runs it, writes its recording line for line, ending where
/// the recording did while the game plays on.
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

  // Past the replay's end the game plays on live, held keys and all, which the recording again leaves out.
  for tick in 0..WALK_TICKS + PLAYED_ON {
    let commands: Vec<GameCommand> = if tick < log.get_end() {
      log.take_at(tick).collect()
    } else {
      vec![press(MovementAction::Left, tick % 2 == 0)]
    };

    observer.on_commands(tick, &commands);
    stepper.step(commands).expect("a step");
    observer.on_step(&stepper);
  }

  // Read with the observer still held: the recording again ended at its tick, not on drop.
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

  // The same walk, but for a turn at tick 320 and the day's clock run faster from tick 520, which the recording never
  // took.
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
          GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: 60.0 })),
        )
        .expect("in order");
    }
  }

  log.end_at(WALK_TICKS);

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests, WALK_TICKS, recorded.fields);

  step_through(log.into(), &mut check);

  // The three digests before the turn matched; the first after it did not, and only fields are compared past it.
  assert_eq!(check.get_parted_at(), Some(400));
  assert_eq!(check.count_matched(), 3);

  // The verdict says it parted; recorded again, the parting is expected and passes.
  let verdict: GameReplayVerdict = check.share_verdict().get().expect("a verdict").clone();

  // The walk faced on at tick 350, so by the digest the turn shows not in the intent but where it took the player: its
  // record's place, its mover, its body and the firearm holder following its look. The clock parts at the first digest
  // after it changed, though the replay had parted before, and what runs by it after.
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

/// A recording made before fields were named, its header naming none and its digests holding no values, reads and
/// replays as before, and its parting says it names no fields.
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
  let mut followed: GameReplayCheck = GameReplayCheck::new(digests.clone(), WALK_TICKS, Vec::new());
  let mut parted: GameReplayCheck = GameReplayCheck::new(digests, WALK_TICKS, Vec::new());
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

/// Returns the walk commands with the day sped up at tick 300 and advanced to 22:00 at tick 800.
fn timed_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);

  match tick {
    300 => commands.push(GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor {
      factor: 60.0,
    }))),
    800 => commands.push(GameCommand::World(GameWorldCommand::Time(GameTimeCommand::AdvanceTo {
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
          command: GameRecordedCommand::World(GameWorldCommand::Time(command)),
          ..
        } => Some(command),
        _ => None,
      },
    )
    .collect();

  // Both time commands are in the file as written, and the digests part from the walk's own where the time does.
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

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), WALK_TICKS, recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());

  xrf_fs::remove_file(&timed).expect("the recording is removed");
  xrf_fs::remove_file(&plain).expect("the recording is removed");
}

/// Returns the walk commands with a refused time factor sent at tick 300.
fn refused_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);

  if tick == 300 {
    commands.push(GameCommand::World(GameWorldCommand::Time(GameTimeCommand::SetFactor {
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

  // The refused command is the tick's as a taken one is, so the file holds it; and it changed nothing.
  assert_eq!(recorded.log.len(), walked.log.len() + 1);
  assert!(
    xrf_fs::read_to_string(&refused)
      .expect("the recording reads")
      .lines()
      .any(
        |line| match serde_json::from_str::<GameRecordingLine>(line).expect("a line") {
          GameRecordingLine::Command {
            tick,
            command: GameRecordedCommand::World(GameWorldCommand::Time(command)),
          } => tick == 300 && command == GameTimeCommand::SetFactor { factor: 0.0 },
          _ => false,
        }
      )
  );
  assert_eq!(recorded.digests, walked.digests);

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), WALK_TICKS, recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());

  xrf_fs::remove_file(&refused).expect("the recording is removed");
  xrf_fs::remove_file(&plain).expect("the recording is removed");
}

/// Returns the walk commands with the player's use key pressed at tick 300, looking at nothing.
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

  // The use is the tick's command, kept by the file as the key sent it, not as what it met; meeting nothing, it
  // changed nothing.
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
              GameRecordedCommand::Control(GameControlCommand {
                creature,
                control: GameControl::Use,
              }),
          } => tick == 300 && creature == player_id().get_raw(),
          _ => false,
        }
      )
  );
  assert_eq!(recorded.digests, walked.digests);

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), WALK_TICKS, recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());

  xrf_fs::remove_file(&used).expect("the recording is removed");
  xrf_fs::remove_file(&plain).expect("the recording is removed");
}

/// Section of the rifles the dropping and searching walks hold.
const RIFLE: &str = "wpn_test";

/// Creates the walking game whose inventory knows `RIFLE`.
fn armed_state() -> GameState {
  let mut state: GameState = walking_state();

  static_data_mut(&mut state).items = Arc::new(ItemDefinitions::new([(
    String::from(RIFLE),
    ItemDefinition {
      slot: Some(InventoryConfig::RIFLE_SLOT),
      is_ruck_default: false,
      ..ItemDefinition::new(ClsId::WpAk74)
    },
  )]));

  state
}

/// Creates a stepper of the walking game whose inventory knows `RIFLE`.
fn armed_stepper() -> LoopStepper<GameState> {
  LoopStepper::new(STEP, armed_state())
}

/// Returns the walk commands with a rifle given the player at tick 100 and put away at 200, then taken in hand and the
/// hand dropped, both at tick 300.
fn dropping_walk_at(tick: u64) -> Vec<GameCommand> {
  let mut commands: Vec<GameCommand> = commands_at(tick);
  let inventory = |command: InventoryCommand| player_control(GameControl::Inventory(command));

  match tick {
    100 => commands.push(GameCommand::World(GameWorldCommand::Give {
      owner: player_id().get_raw(),
      section: String::from(RIFLE),
    })),
    200 => commands.push(inventory(InventoryCommand::Activate { slot: 0 })),
    300 => commands.extend([
      inventory(InventoryCommand::Activate {
        slot: InventoryConfig::RIFLE_SLOT,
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
        GameCommand::Control(GameControlCommand {
          control: GameControl::Inventory(InventoryCommand::DropActive),
          ..
        })
      )
    });
    commands
  });

  assert_eq!(count_held(&kept), 1, "the rifle is held where nothing drops it");

  let dropped: LoopStepper<GameState> = record_over(&file, armed_stepper(), dropping_walk_at);

  assert_eq!(count_held(&dropped), 0);

  let recorded: Lines = read_lines(&file);
  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), WALK_TICKS, recorded.fields.clone());
  let replayed: LoopStepper<GameState> = step_over(armed_stepper(), recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), recorded.digests.len());
  assert_eq!(count_held(&replayed), 0);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

/// The armed walking game, its player alive beside an inventory box, each holding one rifle.
struct BoxedGame {
  stepper: LoopStepper<GameState>,
  /// The inventory box.
  holder: ObjectId,
  /// The rifle in the box.
  boxed: ObjectId,
  /// The rifle the player holds.
  carried: ObjectId,
}

/// Creates the armed walking game with an inventory box beside its player.
fn boxed_game() -> BoxedGame {
  let mut state: GameState = armed_state();
  let objects: &mut ObjectRegistry = &mut state.world.objects;
  let standing: ObjectPlace = objects.get_place(player_id()).expect("the player stands somewhere");
  let mut create = |section: &str, class: ClsId| -> ObjectId {
    let made: ObjectRecord = ObjectRecord {
      section: String::from(section),
      ..fixture_record(
        String::from(section),
        class,
        standing.position,
        ObjectRecord::NO_SPAWN_ID,
      )
    };

    objects.create(made, standing.level).expect("an id")
  };
  let holder: ObjectId = create("inventory_box", ClsId::SInvBox);
  let (boxed, carried) = (create(RIFLE, ClsId::WpAk74), create(RIFLE, ClsId::WpAk74));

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
  let mut check: GameReplayCheck = GameReplayCheck::new(lines.digests.clone(), WALK_TICKS, lines.fields.clone());
  let replayed: LoopStepper<GameState> = step_over(boxed_game().stepper, lines.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), lines.digests.len());
  assert_eq!(list_held(&replayed, player_id()), [boxed, carried]);

  xrf_fs::remove_file(&file).expect("the recording is removed");
}

/// Steps `game_loop` `ticks` ticks under the developer pause and waits until it stands still.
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

/// Tripwire through a pause: the walk recorded by the loop thread, started paused with commands sent while still and
/// ticks stepped between, reaches the digests of a straight walk and replays to all of them. The file holds neither
/// pause nor step.
#[test]
fn a_walk_paused_and_stepped_while_recorded_replays_to_the_digests_of_one_walked_straight() {
  let file: PathBuf = recording_file("stepped");
  let straight: Walked = walk_taking(begun_commands_at);

  {
    // Paced fast, as the pace is the loop's and no step reads it.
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
    // The loop returned held after the tick its new game began at.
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
    // Dropped, the loop stops and its recorder writes where the session ended.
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

  let mut check: GameReplayCheck = GameReplayCheck::new(recorded.digests.clone(), WALK_TICKS, recorded.fields.clone());

  step_through(recorded.log.into(), &mut check);

  assert_eq!(check.get_parted_at(), None);
  assert_eq!(check.count_matched(), straight_digests.len());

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
      command: GameRecordedCommand::World(GameWorldCommand::Noclip),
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

#[test]
fn replays_a_recording_only_on_the_spawn_it_names_saying_why() {
  let other: Uuid = uuid!("89e55023-10b1-426f-9247-bb680e5fe0c8");
  let refusal: String = header()
    .check_spawn(other)
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(header().check_spawn(SPAWN_GUID).is_ok());
  assert!(
    refusal.contains(&format!(
      "the recording was made from spawn 'all' of GUID {SPAWN_GUID}, and this tree's is {other}"
    )),
    "{refusal}"
  );
}
