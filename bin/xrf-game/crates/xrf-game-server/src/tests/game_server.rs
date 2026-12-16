use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::{Duration, Instant};

use xrf_build_info::build_info;
use xrf_error::XrfResult;
use xrf_game_movement::MovementMode;
use xrf_game_state::{
  GameConfigs, GameFileSystem, GameHost, GameLevel, GameLoadRequest, GameLoadSource, GameRules, GameSpawnStart,
};
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;

use crate::console::game_server_effect::GameServerEffect;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;

/// Upper bound for every wait, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// Parts of a run that shows each load, reading nothing, so its loads stay held until released.
struct ShownParts;

impl GameLoadParts for ShownParts {
  const HAS_VIEW: bool = true;

  type Host = ();
  type Picture = ();
  type Start = ();
  type Level = ();

  fn read_host(_: &GameFileSystem, _: &GameConfigs) -> XrfResult<Self::Host> {
    Ok(())
  }

  fn read_picture(_: &GameFileSystem, _: &str, _: u64) -> Option<Self::Picture> {
    None
  }

  fn read_start(_: &GameHost, _: &GameSpawnStart) -> XrfResult<Self::Start> {
    Ok(())
  }

  fn read_level(_: &Self::Host, _: &GameFileSystem, _: &GameLevel, _: &ThreadPool) -> Self::Level {}
}

/// Returns a tree that is not there, which a load fails to mount.
fn missing_tree() -> PathBuf {
  std::env::temp_dir().join(format!("xrf-game-no-tree-{}", std::process::id()))
}

/// Creates a server of parts `P` on the missing tree.
fn server<P: GameLoadParts>() -> GameServer<P> {
  GameServer::new(
    missing_tree(),
    MovementMode::Fly,
    build_info!(),
    Arc::new(create_test_pool(2)),
    Waker::noop().clone(),
  )
}

/// Starts a new game from spawn `all` on `server`, returning its load and the notice of it.
fn start<P: GameLoadParts>(server: &mut GameServer<P>) -> (GameLoadId, Arc<GameLoadProgress>) {
  let request: GameLoadRequest = server.create_request("all", GameLoadSource::new_game(Some(7), GameRules::default()));
  let load: GameLoadId = server.start(request, false).expect("the load starts");

  match server.take_notices().as_slice() {
    [
      GameServerNotice::Loading {
        load: told,
        name,
        progress,
        ..
      },
    ] => {
      assert_eq!(*told, load);
      assert_eq!(name, "all");

      (load, Arc::clone(progress))
    }
    _ => panic!("a start is told as one load"),
  }
}

/// Waits on `server` and pumps it until its load fails, returning why.
fn wait_failure<P: GameLoadParts>(server: &mut GameServer<P>) -> String {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    // Woken by the opening's answer rather than left to look for it.
    server.wait(WAIT);
    server
      .pump()
      .expect("a failure that is not fatal is told, not returned");

    for notice in server.take_notices() {
      if let GameServerNotice::Failed(failure) = notice {
        return failure;
      }
    }

    assert!(Instant::now() < deadline, "the opening never answered");
  }
}

#[test]
fn starts_with_no_game_until_one_is_started() {
  let server: GameServer<()> = server();

  assert_eq!(server.get_stage(), GameFlowStage::Menu);
  assert!(server.get_simulation().is_none() && server.get_host().is_none());
}

#[test]
fn makes_a_request_of_the_runs_tree_and_mode_from_a_spawn() {
  let request: GameLoadRequest =
    server::<()>().create_request("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  assert_eq!(request.tree, missing_tree());
  assert_eq!(request.spawn, "all");
  assert_eq!(request.game, GameLoadSource::new_game(Some(7), GameRules::default()));
  assert_eq!(request.mode, MovementMode::Fly);
  assert!(request.recording.is_none() && !request.is_paused);
}

#[test]
fn loads_a_started_game_with_none_running_while_it_opens() {
  let mut server: GameServer<()> = server();

  start(&mut server);

  assert_eq!(server.get_stage(), GameFlowStage::Loading);
  assert!(server.get_simulation().is_none());
}

#[test]
fn tells_why_a_game_did_not_open_and_ends_its_hold_unreleased() {
  let mut server: GameServer<ShownParts> = server();
  let (load, progress) = start(&mut server);

  // A release while the game opens settles nothing.
  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Loading);

  let failure: String = wait_failure(&mut server);

  assert!(failure.starts_with("The game did not start: "));
  assert_eq!(server.get_stage(), GameFlowStage::Menu, "a failed load holds nothing");
  // The tree's stage ended with its failure rather than running on.
  assert!(!progress.list_running().contains(&GameLoadStage::Tree));
}

#[test]
fn ignores_a_release_of_a_load_no_longer_held() {
  let mut server: GameServer<ShownParts> = server();
  let (stale, _) = start(&mut server);

  wait_failure(&mut server);

  let (load, _) = start(&mut server);

  server.release(stale);
  server.release(stale);

  assert_eq!(server.get_stage(), GameFlowStage::Loading);
  assert_ne!(stale, load);
}

#[test]
fn stops_a_load_back_to_no_game_once() {
  let mut server: GameServer<()> = server();

  start(&mut server);
  server.stop();

  assert_eq!(server.get_stage(), GameFlowStage::Menu);
  assert!(matches!(server.take_notices().as_slice(), [GameServerNotice::Stopped]));

  server.stop();

  assert!(server.take_notices().is_empty(), "with no game a stop tells nothing");
}

#[test]
fn applies_its_own_effects_and_hands_back_the_rest() {
  let mut server: GameServer<()> = server();

  assert!(server.apply(GameServerEffect::Stop).is_none());
  assert!(matches!(
    server.apply(GameServerEffect::Quit),
    Some(GameServerEffect::Quit)
  ));
  assert!(
    server
      .apply(GameServerEffect::Start {
        spawn: String::from("all"),
        game: GameLoadSource::new_game(Some(7), GameRules::default()),
      })
      .is_none()
  );
  assert_eq!(server.get_stage(), GameFlowStage::Loading);
}
