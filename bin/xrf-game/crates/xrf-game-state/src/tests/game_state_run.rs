//! A walk recorded on a game opened from a tree the test writes, replayed fast-forwarded through the run that waits for
//! its verdict with nothing presenting it, as a check of a recording runs with no window.

use std::path::{Path, PathBuf};

use xrf_error::XrfResult;
use xrf_game_loop::{LoopObserver, LoopStepper};
use xrf_game_objects::ObjectId;
use xrf_game_wire::GameLaunch;

use crate::fixtures::fixture_states::STEP;
use crate::record::game_recording_line::GameRecordingLine;
use crate::record::game_replay_verdict::GameReplayVerdict;
use crate::record::game_state_digest::GameStateDigest;
use crate::run::game_state_run::GameStateRun;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::tests::fixtures::{OpeningTree, SPAWN_GUID, request, spawn_start, walk_at};

/// Length of the recorded walk in ticks.
const TICKS: u64 = 400;

/// Digests the recorded walk holds, one each interval.
const DIGESTS: usize = (TICKS / GameStateDigest::INTERVAL) as usize;

/// Tick of the digest the parted copy changes.
const CHANGED_AT: u64 = 200;

/// Records the walk on `tree`'s game to `file` by stepping it as the loop thread would: the commands seen, the tick
/// stepped, the step seen, by the recorder the game opened with.
fn record_walk(tree: &OpeningTree, file: &Path) {
  let GameSession {
    state, loop_session, ..
  } = tree
    .open(
      &request(tree, Some(GameRecordingRequest::Record(file.to_path_buf()))),
      spawn_start(SPAWN_GUID),
    )
    .expect("the game opens");
  let mut recorder: Box<dyn LoopObserver<GameState>> = loop_session.observer.expect("the recorder watches the game");
  let player: ObjectId = state.world.player;
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, state);

  for tick in 0..TICKS {
    let commands: Vec<GameCommand> = walk_at(player, tick);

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

/// Opens `tree`'s game as `recording` asks and runs it to the replay's verdict.
///
/// # Errors
///
/// Returns the opening's error, the loop's, or the run's refusal.
fn run(tree: &OpeningTree, recording: Option<GameRecordingRequest>) -> XrfResult<GameReplayVerdict> {
  GameStateRun::start(tree.open(&request(tree, recording), spawn_start(SPAWN_GUID))?)?.wait_verdict()
}

/// Writes a copy of the recording `file` to `copy` with the digest at [`CHANGED_AT`] changed.
fn write_parted_copy(file: &Path, copy: &Path) {
  let lines: Vec<String> = std::fs::read_to_string(file)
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

  std::fs::write(copy, lines.join("\n") + "\n").expect("the copy is written");
}

#[test]
fn replays_a_recorded_walk_fast_forwarded_through_the_run_to_every_digest() {
  let tree: OpeningTree = OpeningTree::write("run-walk");
  let file: PathBuf = tree.get_recording("walk");

  record_walk(&tree, &file);

  let verdict: GameReplayVerdict = run(&tree, Some(fast_replay(&file, None))).expect("the replay runs to its verdict");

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
  assert_eq!(verdict.get_exit_code(), 0);
}

#[test]
fn says_where_a_copy_of_the_walk_with_one_digest_changed_parted() {
  let tree: OpeningTree = OpeningTree::write("run-parted");
  let file: PathBuf = tree.get_recording("walk");
  let parted: PathBuf = tree.get_recording("parted");

  record_walk(&tree, &file);
  write_parted_copy(&file, &parted);

  let verdict: GameReplayVerdict =
    run(&tree, Some(fast_replay(&parted, None))).expect("the replay runs to its verdict");

  // The digest before the changed one matched, and nothing is compared past it.
  assert_eq!(verdict.parted_at, Some(CHANGED_AT));
  // Its fields' values kept, the copy names no field that moved: the whole digest alone was changed.
  assert_eq!(verdict.parted_fields, Some(Vec::new()));
  assert_eq!(verdict.matched, 1);
  assert_eq!(verdict.recorded, DIGESTS);
  assert!(!verdict.is_passed());
  assert_eq!(verdict.get_exit_code(), GameLaunch::PARTED_EXIT_CODE);
}

#[test]
fn replays_the_walk_through_the_run_with_its_state_saved_and_loaded_back_every_70_ticks() {
  let tree: OpeningTree = OpeningTree::write("run-save-every");
  let file: PathBuf = tree.get_recording("walk");

  record_walk(&tree, &file);

  let verdict: GameReplayVerdict =
    run(&tree, Some(fast_replay(&file, Some(70)))).expect("the replay runs to its verdict");

  assert_eq!(verdict.parted_at, None);
  assert_eq!(verdict.matched, DIGESTS);
}

#[test]
fn refuses_to_wait_for_the_verdict_of_a_session_replaying_nothing() {
  let tree: OpeningTree = OpeningTree::write("run-live");
  let refusal: String = run(&tree, None)
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(refusal.contains("the session replays no recording"), "{refusal}");
}
