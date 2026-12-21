use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::Instant;

use xrf_build_info::build_info;
use xrf_chunk::ChunkWriter;
use xrf_game_loop::LoopSession;
use xrf_game_movement::MovementMode;
use xrf_game_state::fixtures::fixture_states::travel_state;
use xrf_game_state::{GameRules, GameState};
use xrf_gamemtl::GameMtlFile;
use xrf_job::testing::create_test_pool;
use xrf_streaming::LoadWorkers;
use xrf_testing::GeneratedTree;

use crate::fixtures::fixture_saves::save_context;
use crate::fixtures::fixture_server::WAIT;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_run_host::GameRunHost;
use crate::session::game_level_loader::GameLevelLoader;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_session::GameSession;

/// Writes the tree named `name`, which mounts as a run's host, holding the configs, a material library of none and the
/// level files `levels`, by path, and no spawn: a game started on it fails once its host is built.
fn hosted_tree(name: &str, levels: &[(&str, Vec<u8>)]) -> PathBuf {
  let mut materials: ChunkWriter = ChunkWriter::new();

  GameMtlFile::new(Vec::new(), Vec::new())
    .write(&mut materials)
    .expect("the material library writes");

  GeneratedTree::fill(
    &format!("game/server-{name}/tree"),
    &[
      &[
        ("configs/system.ltx", Vec::new()),
        (GameMtlFile::FILE_NAME, materials.into_bytes()),
      ],
      levels,
    ]
    .concat(),
  )
  .expect("the tree is written")
}

/// Creates a server of parts `P` on the tree at `tree`, moving games by flight, waking nothing but its own waits.
pub fn create_server<P: GameLoadParts>(tree: PathBuf) -> GameServer<P> {
  GameServer::new(
    tree,
    MovementMode::Fly,
    build_info!(),
    LoadWorkers::new(Arc::new(create_test_pool(2))),
    Waker::noop().clone(),
  )
}

/// Creates a server of parts `P` on the tree `name` playing the travel test game, settled on the test graph's first
/// level, its levels read from the tree, which holds none: a start built the run's host before failing on the missing
/// spawn, and the game opened with that host, its notices taken.
pub fn create_played_server<P: GameLoadParts<Start = (), Level = ()>>(name: &str) -> GameServer<P> {
  create_played_server_with(name, &[], |_| {})
}

/// Creates a server playing the travel test game as [`create_played_server`] does, its tree holding the level files
/// `levels`, by path, and its session changed by `change` before its loop starts.
pub(crate) fn create_played_server_with<P: GameLoadParts<Start = (), Level = ()>>(
  name: &str,
  levels: &[(&str, Vec<u8>)],
  change: impl FnOnce(&mut GameSession),
) -> GameServer<P> {
  let mut server: GameServer<P> = create_server(hosted_tree(name, levels));
  let request: GameLoadRequest = server.create_request("all", GameLoadSource::new_game(Some(7), GameRules::default()));

  server.start(request, false);
  wait_failure(&mut server);

  let host: GameRunHost<P> = server.get_host().cloned().expect("the start built the run's host");
  let level: String = String::from("zaton");
  let mut state: GameState = travel_state();

  // One name for the session and its state, as an opening reads both from the spawn.
  state.level.name.clone_from(&level);

  let levels: GameLevelLoader = GameLevelLoader::new(
    Arc::clone(&host.game),
    Arc::clone(&state.static_data.graph),
    Arc::default(),
  );
  let mut session: GameSession = GameSession {
    save_context: Arc::new(save_context(&state.static_data)),
    state,
    loop_session: LoopSession::default(),
    recording: None,
    replay_verdict: None,
    level,
    levels,
    tick: 0,
  };

  change(&mut session);

  server
    .open(GameOpenedSession {
      session,
      host,
      start: (),
      level: (),
      environment: None,
    })
    .expect("the loop starts");
  server.take_notices();

  assert_eq!(server.get_stage(), GameFlowStage::Playing);

  server
}

/// Waits on `server` and pumps it until its load fails, returning why, failing after [`WAIT`].
pub(crate) fn wait_failure<P: GameLoadParts>(server: &mut GameServer<P>) -> String {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    // Woken by the opening's answer rather than left to look for it.
    server.wait(WAIT);
    server
      .pump()
      .expect("a failure that is not fatal is told, not returned");

    for notice in server.take_notices() {
      if let GameServerNotice::Failed { failure, .. } = notice {
        return failure;
      }
    }

    assert!(Instant::now() < deadline, "the opening never answered");
  }
}
