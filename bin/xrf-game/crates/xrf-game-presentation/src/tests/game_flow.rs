use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Wake, Waker};
use std::time::{Duration, Instant};

use rayon::{ThreadPool, ThreadPoolBuilder};
use xrf_build_info::build_info;
use xrf_game_movement::MovementMode;
use xrf_game_state::{GameLoadRequest, GameLoadSource, GameRules};

use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::game_opened::GameOpened;
use crate::load::game_opening::GameOpening;
use crate::load::game_opening_request::GameOpeningRequest;
use crate::play::game_flow::GameFlow;
use crate::play::game_flow_stage::GameFlowStage;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// Returns a tree that is not there, which a load fails to mount.
fn missing_tree() -> PathBuf {
  std::env::temp_dir().join(format!("xrf-game-no-tree-{}", std::process::id()))
}

/// Creates a flow on the missing tree.
fn flow() -> GameFlow {
  GameFlow::new(
    missing_tree(),
    MovementMode::Fly,
    build_info!(),
    pool(),
    Waker::noop().clone(),
  )
}

/// Waker double that notes it was woken.
struct NotingWake(Arc<AtomicBool>);

impl Wake for NotingWake {
  fn wake(self: Arc<Self>) {
    self.0.store(true, Ordering::Release);
  }
}

fn pool() -> Arc<ThreadPool> {
  Arc::new(ThreadPoolBuilder::new().num_threads(2).build().expect("a pool"))
}

#[test]
fn starts_with_no_game_until_one_is_started() {
  let flow: GameFlow = flow();

  assert_eq!(flow.get_stage(), GameFlowStage::Menu);
  assert!(flow.get_running().is_none());
}

#[test]
fn makes_a_request_of_the_runs_tree_and_mode_from_a_spawn() {
  let request: GameLoadRequest = flow().create_request("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  assert_eq!(request.tree, missing_tree());
  assert_eq!(request.spawn, "all");
  assert_eq!(request.game, GameLoadSource::new_game(Some(7), GameRules::default()));
  assert_eq!(request.mode, MovementMode::Fly);
  assert!(request.recording.is_none() && !request.is_paused);
}

#[test]
fn loads_a_started_game_with_none_running_while_it_opens() {
  let mut flow: GameFlow = flow();
  let request: GameLoadRequest = flow.create_request("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  flow.start(request, false, false).expect("the load starts");

  assert_eq!(flow.get_stage(), GameFlowStage::Loading);
  assert!(flow.get_running().is_none());
}

#[test]
fn lists_the_tree_stages_only_for_the_runs_first_load_and_the_renderer_only_at_launch() {
  let first: Vec<GameLoadStage> = GameLoadStage::list(true, true);
  let later: Vec<GameLoadStage> = GameLoadStage::list(false, false);

  assert!(first.contains(&GameLoadStage::Tree) && first.contains(&GameLoadStage::Renderer));
  assert!(!later.contains(&GameLoadStage::Tree) && !later.contains(&GameLoadStage::Renderer));
  assert!(first.contains(&GameLoadStage::Spawn) && later.contains(&GameLoadStage::Spawn));
}

#[test]
fn lists_a_level_changes_collision_only_when_the_game_enters_it() {
  assert_eq!(
    GameLoadStage::list_travel(true),
    [GameLoadStage::Level, GameLoadStage::Physics, GameLoadStage::Streaming]
  );
  assert_eq!(
    GameLoadStage::list_travel(false),
    [GameLoadStage::Level, GameLoadStage::Streaming],
    "a replay entered it already"
  );
}

#[test]
fn moves_no_game_to_a_level_while_none_is_played() {
  let mut flow: GameFlow = flow();

  assert!(flow.jump_to_level("jupiter").is_err());
  assert!(flow.list_levels().is_empty());

  flow
    .start(
      flow.create_request("all", GameLoadSource::new_game(Some(7), GameRules::default())),
      false,
      false,
    )
    .expect("the load starts");

  assert!(flow.jump_to_level("jupiter").is_err(), "a game loading moves nowhere");
  assert_eq!(flow.get_stage(), GameFlowStage::Loading);
}

#[test]
fn tells_why_a_game_did_not_open() {
  let progress: Arc<GameLoadProgress> = Arc::new(GameLoadProgress::new(&GameLoadStage::list(true, false)));
  let woken: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
  let opening: GameOpening = GameOpening::start(
    GameOpeningRequest {
      load: GameLoadRequest {
        tree: missing_tree(),
        spawn: String::from("all"),
        game: GameLoadSource::new_game(Some(7), GameRules::default()),
        mode: MovementMode::Fly,
        recording: None,
        is_paused: false,
      },
      host: None,
      build: build_info!(),
    },
    pool(),
    Arc::clone(&progress),
    Waker::from(Arc::new(NotingWake(Arc::clone(&woken)))),
  )
  .expect("the load starts");
  let deadline: Instant = Instant::now() + WAIT;

  let error: String = loop {
    let session = opening.take().into_iter().find_map(|event| match event {
      GameOpened::Session(session) => Some(*session),
      GameOpened::Host(_) | GameOpened::Picture(_) => None,
    });

    if let Some(session) = session {
      break session
        .err()
        .expect("a tree that is not there opens nothing")
        .to_string();
    }

    assert!(Instant::now() < deadline, "the opening never answered");
    std::thread::sleep(Duration::from_millis(5));
  };

  assert!(!error.is_empty());
  // The main thread was woken to the answer rather than left to look for it.
  assert!(woken.load(Ordering::Acquire));
  // The tree's stage ended with its failure rather than running on.
  assert!(!progress.list_running().contains(&GameLoadStage::Tree));
}
