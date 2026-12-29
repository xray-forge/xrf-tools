//! Recorded walks replayed fast-forwarded by the loop to their verdicts.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_loop::{GameLoop, LoopObserver, LoopStepper};
use xrf_game_objects::ObjectId;
use xrf_game_state::fixtures::difficulty_fixtures::choose_presets;
use xrf_game_state::fixtures::fixture_starts::world_start;
use xrf_game_state::fixtures::fixture_states::{STEP, world_command};
use xrf_game_state::fixtures::fixture_walks::walk_begun_at;
use xrf_game_state::{DifficultyCommand, GameCommand, GameRules, GameState, GameStateDigest, GameWorldCommand};

use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::game_session_request::GameSessionRequest;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_recording_line::GameRecordingLine;
use crate::session::record::game_replay::GameReplay;
use crate::session::record::game_replay_outcome::GameReplayOutcome;
use crate::session::record::game_replay_verdict::{GameReplayVerdict, GameReplayVerdictSlot};
use crate::tests::session::fixtures::{OpeningTree, new_game, request};

const WAIT: Duration = Duration::from_secs(10);

const TICKS: u64 = 400;

const DIGESTS: usize = (TICKS / GameStateDigest::INTERVAL) as usize;

const CHANGED_AT: u64 = 200;

fn record_walk(tree: &OpeningTree, file: &Path) {
  record(tree, file, GameRules::default(), walk_begun_at);
}

fn record(tree: &OpeningTree, file: &Path, rules: GameRules, commands_at: impl Fn(ObjectId, u64) -> Vec<GameCommand>) {
  let GameSession {
    state, loop_session, ..
  } = tree
    .open(
      &GameSessionRequest {
        game: new_game(rules),
        ..request(Some(GameRecordingRequest::Record(file.to_path_buf())))
      },
      world_start(),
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

fn fast_replay(file: &Path, save_every: Option<u64>) -> GameRecordingRequest {
  GameRecordingRequest::Replay {
    file: file.to_path_buf(),
    record: None,
    is_fast_forward: true,
    is_exit_at_end: true,
    save_every,
  }
}

/// Replays `recording` on `tree` to its verdict.
///
/// # Errors
///
/// Returns the opening's error.
fn run(tree: &OpeningTree, recording: GameRecordingRequest) -> XrfResult<GameReplayVerdict> {
  run_request(tree, &request(Some(recording)))
}

/// Replays `request` on `tree` to its verdict, and fails after [`WAIT`].
///
/// # Errors
///
/// Returns the opening's error.
fn run_request(tree: &OpeningTree, request: &GameSessionRequest) -> XrfResult<GameReplayVerdict> {
  let GameSession {
    state,
    loop_session,
    replay_verdict,
    tick,
    ..
  } = tree.open(request, world_start())?;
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

  // Only the changed digest differs, and nothing is compared after it.
  assert_eq!(verdict.parted_at, Some(CHANGED_AT));
  // Only the whole digest was changed, so no field differs.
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

/// A command changes a difficulty during the walk, but the header names the preset it started with.
#[test]
fn replays_a_walk_recorded_at_chosen_presets_by_the_rules_its_header_names() {
  let tree: OpeningTree = OpeningTree::write("run-difficulties").with_difficulties();
  let file: PathBuf = tree.get_recording("hard");
  let hard: GameRules = choose_presets(&[("gameplay", "stalker"), ("my_mod.survival", "hard")]);

  record(&tree, &file, hard.clone(), |player, tick| {
    let mut commands: Vec<GameCommand> = walk_begun_at(player, tick);

    if tick == CHANGED_AT + 50 {
      commands.push(world_command(GameWorldCommand::ChangeDifficulty(
        DifficultyCommand::SetPreset {
          difficulty: String::from("gameplay"),
          preset: String::from("master"),
        },
      )));
    }

    commands
  });

  let header: GameRecordingHeader = GameReplay::read_header(&file).expect("the header reads");
  let replayed = |rules: GameRules| {
    run_request(
      &tree,
      &GameSessionRequest {
        game: new_game(rules),
        ..request(Some(fast_replay(&file, None)))
      },
    )
  };
  let verdict: GameReplayVerdict = replayed(header.rules.clone()).expect("the replay runs to its verdict");
  let refusal: String = replayed(GameRules::default())
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert_eq!(header.rules, hard);
  assert_eq!(verdict.parted_at, None);
  assert_eq!(verdict.matched, DIGESTS);
  assert!(
    refusal.contains(concat!(
      r#""my_mod.survival":{"preset":"hard"}}}, and the game it opens plays by "#,
      r#"{"difficulties":{"gameplay":{"preset":"stalker"},"my_mod.survival":{"preset":"normal"}}}"#
    )),
    "{refusal}"
  );
}
