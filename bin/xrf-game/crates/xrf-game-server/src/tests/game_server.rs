use std::path::PathBuf;
use std::sync::Arc;
use std::task::Waker;
use std::time::{Duration, Instant};

use xrf_build_info::build_info;
use xrf_chunk::ChunkWriter;
use xrf_error::XrfResult;
use xrf_game_loop::LoopSession;
use xrf_game_movement::MovementMode;
use xrf_game_state::fixtures::fixture_states::{NEXT_LEVEL, level_loader, next_level, save_context, travel_state};
use xrf_game_state::{
  GameCommand, GameConfigs, GameFileSystem, GameHost, GameLevel, GameLoadRequest, GameLoadSource, GamePauseReason,
  GameRules, GameSession, GameSpawnStart, GameState, GameWorldCommand,
};
use xrf_gamemtl::GameMtlFile;
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;
use xrf_testing::GeneratedTree;

use crate::console::game_server_effect::GameServerEffect;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::load::opening::game_run_host::GameRunHost;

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

/// Writes the tree named `name`, which mounts as a run's host, holding the configs and a material library of none, and
/// no spawn or level: a game started on it fails once its host is built, and a level change on it reads nothing.
fn hosted_tree(name: &str) -> PathBuf {
  let mut materials: ChunkWriter = ChunkWriter::new();

  GameMtlFile::new(Vec::new(), Vec::new())
    .write(&mut materials)
    .expect("the material library writes");

  GeneratedTree::fill(
    &format!("game/server-{name}/tree"),
    &[
      ("configs/system.ltx", Vec::new()),
      (GameMtlFile::FILE_NAME, materials.into_bytes()),
    ],
  )
  .expect("the tree is written")
}

/// Creates a server of parts `P` on the missing tree.
fn server<P: GameLoadParts>() -> GameServer<P> {
  server_on(missing_tree())
}

/// Creates a server of parts `P` on the tree at `tree`.
fn server_on<P: GameLoadParts>(tree: PathBuf) -> GameServer<P> {
  GameServer::new(
    tree,
    MovementMode::Fly,
    build_info!(),
    Arc::new(create_test_pool(2)),
    Waker::noop().clone(),
  )
}

/// Creates a server of parts `P` on the tree `name` playing the travel test game, settled on the test graph's first
/// level, its levels read from the tree: a start built the run's host before failing on the missing spawn, and the
/// game opened with that host.
fn played<P: GameLoadParts<Start = (), Level = ()>>(name: &str) -> GameServer<P> {
  let mut server: GameServer<P> = server_on(hosted_tree(name));

  start(&mut server);
  wait_failure(&mut server);

  let host: GameRunHost<P> = server.get_host().cloned().expect("the start built the run's host");
  let state: GameState = travel_state();
  let session: GameSession = GameSession {
    save_context: Arc::new(save_context(&state.static_data)),
    state,
    loop_session: LoopSession::default(),
    recording: None,
    replay_verdict: None,
    level: String::from("zaton"),
    levels: level_loader(Arc::clone(&host.game), Arc::new(create_test_pool(1))),
    tick: 0,
  };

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

/// Returns `server`'s running game.
fn simulation<P: GameLoadParts>(server: &GameServer<P>) -> &GameSimulation {
  server.get_simulation().expect("a game runs")
}

/// Waits until `server`'s loop is held for a level change, or not, as `is_held` asks.
fn wait_load_pause<P: GameLoadParts>(server: &GameServer<P>, is_held: bool) {
  let deadline: Instant = Instant::now() + WAIT;

  while simulation(server).get_pace().is_held_by(GamePauseReason::LOAD) != is_held {
    assert!(
      Instant::now() < deadline,
      "the loop's pace never followed the level change"
    );
    std::thread::sleep(Duration::from_millis(1));
  }
}

/// Enters the test graph's next level in `server`'s loop with no level change, as a replay enters a level inside it.
fn enter_in_loop<P: GameLoadParts>(server: &GameServer<P>) {
  simulation(server)
    .send(GameCommand::World(GameWorldCommand::ReplaceLevel(Box::new(
      next_level(Some(NEXT_LEVEL), None),
    ))))
    .expect("a live loop takes it");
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

#[test]
fn refuses_to_travel_unless_the_game_is_settled() {
  let mut server: GameServer<()> = server();
  let refusal = |server: &mut GameServer<()>| server.travel("jupiter").expect_err("refused").to_string();

  assert!(refusal(&mut server).contains("a level changes only in a game played, with no load running"));

  start(&mut server);

  assert!(
    refusal(&mut server).contains("a level changes only in a game played"),
    "a game loading moves nowhere"
  );
  assert_eq!(server.get_stage(), GameFlowStage::Loading);
}

#[test]
fn holds_a_travel_and_its_loop_until_it_settles_or_fails() {
  let mut server: GameServer<ShownParts> = played("travel-hold");

  server.travel("jupiter").expect("a settled game travels");

  let load: GameLoadId = match server.take_notices().as_slice() {
    [GameServerNotice::Loading { load, name, .. }] => {
      assert_eq!(name, "jupiter");

      *load
    }
    _ => panic!("a travel is told as one load"),
  };

  assert_eq!(server.get_stage(), GameFlowStage::Loading);
  assert!(server.travel("jupiter").is_err(), "a travel running refuses another");
  wait_load_pause(&server, true);

  // A view giving way while the level reads settles nothing.
  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Loading);

  // The tree holds no level: the game stays on its own, its loop released.
  let failure: String = wait_failure(&mut server);

  assert!(failure.starts_with("The level did not load: "), "{failure}");
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  assert_eq!(simulation(&server).get_level(), "zaton");
  wait_load_pause(&server, false);
}

#[test]
fn takes_a_level_the_loop_entered_as_the_games_with_no_view() {
  let mut server: GameServer<()> = played("follow-headless");
  let deadline: Instant = Instant::now() + WAIT;

  enter_in_loop(&server);

  while simulation(&server).get_entered() == 0 {
    assert!(Instant::now() < deadline, "the server never followed the level");
    server.wait(WAIT);
    server.pump().expect("the game runs on");
  }

  assert_eq!(simulation(&server).get_level(), "jupiter");
  assert!(server.take_notices().is_empty(), "nothing reads a level no view shows");
  assert_eq!(server.get_stage(), GameFlowStage::Playing);

  server.pump().expect("the game runs on");

  assert!(server.take_notices().is_empty(), "the level is followed once");
}

#[test]
fn reads_a_level_the_loop_entered_for_a_view_under_a_load() {
  let mut server: GameServer<ShownParts> = played("follow-shown");

  enter_in_loop(&server);

  // The tree holds no level: the change fails, the level passed so it is not read again.
  let failure: String = wait_failure(&mut server);

  assert!(failure.starts_with("The level did not load: "), "{failure}");
  assert_eq!(simulation(&server).get_entered(), 1);
  assert_eq!(
    simulation(&server).get_level(),
    "zaton",
    "a level not shown is not the game's"
  );
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
}
