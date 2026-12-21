//! A walk recorded on a game opened from a tree the test writes, replayed fast-forwarded by the loop its session opens
//! to the verdict at its end, by the rules its header names.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_contract::Difficulty;
use xrf_game_loop::{GameLoop, LoopObserver, LoopStepper};
use xrf_game_objects::ObjectId;
use xrf_game_state::fixtures::fixture_starts::{SEED, SPAWN_GUID, spawn_start};
use xrf_game_state::fixtures::fixture_states::STEP;
use xrf_game_state::fixtures::fixture_walks::walk_begun_at;
use xrf_game_state::{GameCommand, GameRules, GameState, GameStateDigest, GameWorldCommand};

use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_recording_line::GameRecordingLine;
use crate::session::record::game_replay::GameReplay;
use crate::session::record::game_replay_outcome::GameReplayOutcome;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};
use crate::tests::session::fixtures::{OpeningTree, request};

/// Upper bound for a replay's wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// Length of the recorded walk in ticks.
const TICKS: u64 = 400;

/// Digests the recorded walk holds, one each interval.
const DIGESTS: usize = (TICKS / GameStateDigest::INTERVAL) as usize;

/// Tick of the digest the parted copy changes.
const CHANGED_AT: u64 = 200;

/// Records the walk on `tree`'s game to `file`, played by the default rules.
fn record_walk(tree: &OpeningTree, file: &Path) {
  record(tree, file, GameRules::default(), walk_begun_at);
}

/// Records on `tree`'s new game played by `rules` to `file` the commands `commands_at` gives its player each tick, by
/// stepping it as the loop thread would: the commands seen, the tick stepped, the step seen, by the recorder the game
/// opened with.
fn record(tree: &OpeningTree, file: &Path, rules: GameRules, commands_at: impl Fn(ObjectId, u64) -> Vec<GameCommand>) {
  let GameSession {
    state, loop_session, ..
  } = tree
    .open(
      &GameLoadRequest {
        game: GameLoadSource::New { seed: SEED, rules },
        ..request(tree, Some(GameRecordingRequest::Record(file.to_path_buf())))
      },
      spawn_start(SPAWN_GUID),
    )
    .expect("the game opens");
  let mut recorder: Box<dyn LoopObserver<GameState>> = loop_session.observer.expect("the recorder watches the game");
  let player: ObjectId = state.world.player;
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);

  for tick in 0..TICKS {
    let commands: Vec<GameCommand> = commands_at(player, tick);

    recorder.on_commands(tick, &commands);
    stepper.step(commands).expect("a step");
    recorder.on_step(&stepper);
  }
}

/// Creates the request to replay `file` fast-forwarded to its end, saved and loaded back every `save_every` ticks when
/// given, and recorded nowhere.
fn fast_replay(file: &Path, save_every: Option<u64>) -> GameRecordingRequest {
  GameRecordingRequest::Replay {
    file: file.to_path_buf(),
    record: None,
    is_fast_forward: true,
    is_exit_at_end: true,
    save_every,
  }
}

/// Opens `tree`'s game replaying as `recording` asks and runs it to the replay's verdict.
///
/// # Errors
///
/// Returns the opening's error.
fn run(tree: &OpeningTree, recording: GameRecordingRequest) -> XrfResult<GameReplayVerdict> {
  run_request(tree, &request(tree, Some(recording)))
}

/// Opens `tree`'s game as the replay `request` asks and runs its loop to the replay's verdict, failing after [`WAIT`].
///
/// # Errors
///
/// Returns the opening's error.
fn run_request(tree: &OpeningTree, request: &GameLoadRequest) -> XrfResult<GameReplayVerdict> {
  let GameSession {
    state,
    loop_session,
    replay_verdict,
    tick,
    ..
  } = tree.open(request, spawn_start(SPAWN_GUID))?;
  let verdict: GameReplayVerdictSlot = replay_verdict.expect("a replay has a verdict");
  let game: GameLoop<GameState> = state.start_loop(tick, loop_session)?;
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    if let Some(verdict) = verdict.get() {
      return Ok(verdict.clone());
    }

    game.get_snapshots().get_status().check().expect("the loop steps");
    assert!(Instant::now() < deadline, "the replay never ended");
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Writes a copy of the recording `file` to `copy` with the digest at [`CHANGED_AT`] changed.
fn write_parted_copy(file: &Path, copy: &Path) {
  let lines: Vec<String> = xrf_fs::read_to_string(file)
    .expect("the recording reads")
    .lines()
    .map(
      |line| match serde_json::from_str::<GameRecordingLine>(line).expect("a recording's line") {
        GameRecordingLine::Digest {
          tick: CHANGED_AT,
          fields,
          ..
        } => serde_json::to_string(&GameRecordingLine::Digest {
          tick: CHANGED_AT,
          digest: String::from("0000000000000000"),
          fields,
        })
        .expect("the line writes"),
        _ => line.to_owned(),
      },
    )
    .collect();

  xrf_fs::write(copy, lines.join("\n") + "\n").expect("the copy is written");
}

#[test]
fn replays_a_recorded_walk_fast_forwarded_to_every_digest() {
  let tree: OpeningTree = OpeningTree::write("run-walk");
  let file: PathBuf = tree.get_recording("walk");

  record_walk(&tree, &file);

  let verdict: GameReplayVerdict = run(&tree, fast_replay(&file, None)).expect("the replay runs to its verdict");

  assert_eq!(
    verdict,
    GameReplayVerdict {
      end: TICKS,
      matched: DIGESTS,
      recorded: DIGESTS,
      parted_at: None,
      parted_fields: Some(Vec::new()),
      is_recorded_again: false,
    }
  );
  assert_eq!(verdict.get_outcome(), GameReplayOutcome::Passed);
}

#[test]
fn says_where_a_copy_of_the_walk_with_one_digest_changed_parted() {
  let tree: OpeningTree = OpeningTree::write("run-parted");
  let file: PathBuf = tree.get_recording("walk");
  let parted: PathBuf = tree.get_recording("parted");

  record_walk(&tree, &file);
  write_parted_copy(&file, &parted);

  let verdict: GameReplayVerdict = run(&tree, fast_replay(&parted, None)).expect("the replay runs to its verdict");

  // The digest before the changed one matched, and nothing is compared past it.
  assert_eq!(verdict.parted_at, Some(CHANGED_AT));
  // Its fields' values kept, the copy names no field that moved: the whole digest alone was changed.
  assert_eq!(verdict.parted_fields, Some(Vec::new()));
  assert_eq!(verdict.matched, 1);
  assert_eq!(verdict.recorded, DIGESTS);
  assert_eq!(verdict.get_outcome(), GameReplayOutcome::Parted);
}

#[test]
fn replays_the_walk_with_its_state_saved_and_loaded_back_every_70_ticks() {
  let tree: OpeningTree = OpeningTree::write("run-save-every");
  let file: PathBuf = tree.get_recording("walk");

  record_walk(&tree, &file);

  let verdict: GameReplayVerdict = run(&tree, fast_replay(&file, Some(70))).expect("the replay runs to its verdict");

  assert_eq!(verdict.parted_at, None);
  assert_eq!(verdict.matched, DIGESTS);
}

/// A walk recorded from a new game at the veteran's difficulty, made the master's by a world command on the way, names
/// the veteran's in its header and replays to every digest by the rules the header names, as the binary starts a
/// replay; a replay opening it at the default difficulty is refused at its start rather than parting later.
#[test]
fn replays_a_walk_recorded_at_the_veterans_difficulty_by_the_rules_its_header_names() {
  let tree: OpeningTree = OpeningTree::write("run-veteran");
  let file: PathBuf = tree.get_recording("veteran");
  let veteran: GameRules = GameRules {
    difficulty: Difficulty::Veteran,
  };

  record(&tree, &file, veteran, |player, tick| {
    let mut commands: Vec<GameCommand> = walk_begun_at(player, tick);

    if tick == CHANGED_AT + 50 {
      commands.push(GameCommand::World(GameWorldCommand::SetDifficulty(Difficulty::Master)));
    }

    commands
  });

  let header: GameRecordingHeader = GameReplay::read_header(&file).expect("the header reads");
  let replayed = |rules: GameRules| {
    run_request(
      &tree,
      &GameLoadRequest {
        game: GameLoadSource::New {
          seed: header.seed,
          rules,
        },
        ..request(&tree, Some(fast_replay(&file, None)))
      },
    )
  };
  let verdict: GameReplayVerdict = replayed(header.rules).expect("the replay runs to its verdict");
  let refusal: String = replayed(GameRules::default())
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert_eq!(header.rules, veteran);
  assert_eq!(verdict.parted_at, None);
  assert_eq!(verdict.matched, DIGESTS);
  assert!(
    refusal
      .contains(r#"names the rules {"difficulty":"veteran"}, and the game it opens plays by {"difficulty":"stalker"}"#),
    "{refusal}"
  );
}
