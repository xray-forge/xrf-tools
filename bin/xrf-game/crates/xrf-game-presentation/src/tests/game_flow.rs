use std::sync::Arc;
use std::task::Waker;

use rayon::ThreadPoolBuilder;
use xrf_build_info::build_info;
use xrf_game_movement::MovementMode;
use xrf_game_server::{GameFlowStage, GameServer};
use xrf_game_state::{GameLoadSource, GameRules};

use crate::load::game_presentation_load::GamePresentationLoad;
use crate::play::game_flow::GameFlow;

/// Creates a server on a tree that is not there, which a load fails to mount.
fn server() -> GameServer<GamePresentationLoad> {
  GameServer::new(
    std::env::temp_dir().join(format!("xrf-game-no-tree-{}", std::process::id())),
    MovementMode::Fly,
    build_info!(),
    Arc::new(ThreadPoolBuilder::new().num_threads(2).build().expect("a pool")),
    Waker::noop().clone(),
  )
}

#[test]
fn moves_no_game_to_a_level_while_none_is_played() {
  let mut flow: GameFlow = GameFlow::default();
  let mut server: GameServer<GamePresentationLoad> = server();

  assert!(flow.jump_to_level(&server, "jupiter").is_err());
  assert!(flow.get_running().is_none());

  server.start_spawn("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  assert!(
    flow.jump_to_level(&server, "jupiter").is_err(),
    "a game loading moves nowhere"
  );
  assert_eq!(flow.get_stage(&server), GameFlowStage::Loading);
}
