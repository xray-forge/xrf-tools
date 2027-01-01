use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::Instant;

use xray_chunk::ChunkWriter;
use xray_gamemtl::GameMtlFile;
use xrf_build_info::build_info;
use xrf_game_loop::LoopSession;
use xrf_game_movement::MovementMode;
use xrf_game_state::fixtures::fixture_states::travel_state;
use xrf_game_state::{GameState, NewGameOptions};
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

/// Writes the tree `name` with configs, an empty material library and the level files `levels`, by path. It mounts as a
/// run's host but declares no level, so a game started on it fails after its host is built.
pub(crate) fn hosted_tree(name: &str, levels: &[(&str, Vec<u8>)]) -> PathBuf {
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

/// Creates a server of parts `P` on the tree at `tree`, with movement by flight.
pub fn create_server<P: GameLoadParts>(tree: PathBuf) -> GameServer<P> {
  GameServer::new(
    tree,
    MovementMode::Fly,
    build_info!(),
    LoadWorkers::new(Arc::new(create_test_pool(2))),
    Waker::noop().clone(),
  )
}

/// Creates a server of parts `P` that plays the travel test game on the test graph's first level. Its tree `name` holds
/// no levels, and its notices are already taken.
pub fn create_played_server<P: GameLoadParts<Start = (), Level = ()>>(name: &str) -> GameServer<P> {
  create_played_server_with(name, &[], |_| {})
}

/// Creates a server as [`create_played_server`] does, with the level files `levels`, by path, in its tree and with
/// `change` applied to the session before its loop starts.
pub(crate) fn create_played_server_with<P: GameLoadParts<Start = (), Level = ()>>(
  name: &str,
  levels: &[(&str, Vec<u8>)],
  change: impl FnOnce(&mut GameSession),
) -> GameServer<P> {
  let mut server: GameServer<P> = create_server(hosted_tree(name, levels));
  let request: GameLoadRequest = server.create_request(GameLoadSource::New(NewGameOptions {
    seed: Some(7),
    ..NewGameOptions::default()
  }));

  server.start(request, false);
  wait_failure(&mut server);

  let opened: GameOpenedSession<P> = create_opened_session(&server, change);

  server.open(opened).expect("the loop starts");
  server.take_notices();

  assert_eq!(server.get_stage(), GameFlowStage::Playing);

  server
}

/// Creates the session of the travel test game as an opening on `server` reads it, with `change` applied. The server's
/// host must be built.
pub(crate) fn create_opened_session<P: GameLoadParts<Start = (), Level = ()>>(
  server: &GameServer<P>,
  change: impl FnOnce(&mut GameSession),
) -> GameOpenedSession<P> {
  let host: GameRunHost<P> = server.get_host().cloned().expect("the start built the run's host");
  let level: String = String::from("shore");
  let mut state: GameState = travel_state();

  // The session and its state share one level name, as an opening reads both from the world.
  state.level.name.clone_from(&level);

  let levels: GameLevelLoader = GameLevelLoader::new(Arc::clone(&host.game), Arc::clone(&state.static_data.graph));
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

  GameOpenedSession {
    session,
    host,
    start: (),
    level: (),
    environment: None,
  }
}

/// Pumps `server` until its load fails and returns the failure. Panics after [`WAIT`].
pub(crate) fn wait_failure<P: GameLoadParts>(server: &mut GameServer<P>) -> String {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    // Wakes on the opening's answer instead of polling for it.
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
