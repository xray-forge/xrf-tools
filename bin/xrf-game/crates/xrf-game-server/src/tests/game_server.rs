use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_game_loop::{LoopFrame, LoopPace, LoopState};
use xrf_game_movement::MovementMode;
use xrf_game_state::fixtures::difficulty_fixtures::choose_presets;
use xrf_game_state::{GameFrame, GamePauseReason, GameRules, NewGameOptions};
use xrf_testing::GeneratedResources;

use crate::console::game_server_effect::GameServerEffect;
use crate::fixtures::fixture_game_server::{
  create_opened_session, create_played_server, create_played_server_with, create_server, hosted_tree, wait_failure,
};
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::host::game_host::GameHost;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::load::game_load_progress::GameLoadProgress;
use crate::load::game_load_stage::GameLoadStage;
use crate::load::opening::game_opened_session::GameOpenedSession;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::tests::fixtures::{ShownParts, wait_load_pause};

const WAIT: Duration = Duration::from_secs(10);

fn options() -> NewGameOptions {
  NewGameOptions {
    seed: Some(7),
    ..NewGameOptions::default()
  }
}

fn missing_tree() -> PathBuf {
  GeneratedResources::path("game/server-no-tree")
}

fn server<P: GameLoadParts>() -> GameServer<P> {
  create_server(missing_tree())
}

fn simulation<P: GameLoadParts>(server: &GameServer<P>) -> &GameSimulation {
  server.get_simulation().expect("a game runs")
}

fn start<P: GameLoadParts>(server: &mut GameServer<P>) -> (GameLoadId, Arc<GameLoadProgress>) {
  let request: GameLoadRequest = server.create_request(GameLoadSource::New(options()));
  let load: GameLoadId = server.start(request, false);

  match server.take_notices().as_slice() {
    [
      GameServerNotice::Loading {
        load: told,
        kind: GameLoadKind::Opening,
        name,
        progress,
        ..
      },
    ] => {
      assert_eq!(*told, load);
      assert_eq!(name, "a new game");

      (load, Arc::clone(progress))
    }
    _ => panic!("a start is told as one load"),
  }
}

#[test]
fn starts_with_no_game_until_one_is_started() {
  let server: GameServer<()> = server();

  assert_eq!(server.get_stage(), GameFlowStage::Menu);
  assert!(server.get_simulation().is_none() && server.get_host().is_none());
}

/// Pumps `server` until its host opens or fails, and returns whether it opened or the failure.
fn wait_host<P: GameLoadParts>(server: &mut GameServer<P>) -> Result<(), String> {
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    server.wait(WAIT);
    server.pump().expect("no game faults");

    match server.take_notices().as_slice() {
      [] => assert!(Instant::now() < deadline, "the host never answered"),
      [GameServerNotice::Host(_)] => return Ok(()),
      [GameServerNotice::HostFailed(failure)] => return Err(failure.clone()),
      _ => panic!("a host's opening is told once and alone"),
    }
  }
}

/// Pumps `server` until its game fails to start, and returns the hosts told meanwhile.
fn wait_opening(server: &mut GameServer<()>) -> usize {
  let deadline: Instant = Instant::now() + WAIT;
  let mut hosts: usize = 0;

  loop {
    server.wait(WAIT);
    server.pump().expect("no game faults");

    for notice in server.take_notices() {
      match notice {
        GameServerNotice::Host(_) => hosts += 1,
        GameServerNotice::Failed { .. } => return hosts,
        _ => {}
      }
    }

    assert!(Instant::now() < deadline, "the opening never answered");
  }
}

#[test]
fn opens_the_host_before_any_game_and_starts_the_first_on_it() {
  let mut server: GameServer<()> = create_server(hosted_tree("host-first", &[]));

  server.open_host();

  assert_eq!(server.get_stage(), GameFlowStage::Menu, "the menu stands meanwhile");
  assert_eq!(wait_host(&mut server), Ok(()));
  assert!(server.get_host().is_some());

  let host: Arc<GameHost> = Arc::clone(&server.get_host().expect("opened").game);

  server.open_host();
  start(&mut server);
  assert_eq!(wait_opening(&mut server), 0, "no second host");
  assert!(Arc::ptr_eq(&host, &server.get_host().expect("kept").game));
}

#[test]
fn starts_a_game_while_its_host_opens_and_keeps_the_games_own() {
  let mut server: GameServer<()> = create_server(hosted_tree("host-beside", &[]));

  server.open_host();
  start(&mut server);

  assert_eq!(wait_opening(&mut server), 1, "the game's, told once");

  let host: Arc<GameHost> = Arc::clone(&server.get_host().expect("the game's").game);

  // Long enough for the other to end too.
  server.wait(Duration::from_millis(100));
  server.pump().expect("nothing to pump");
  assert!(server.take_notices().is_empty(), "the other is discarded");
  assert!(Arc::ptr_eq(&host, &server.get_host().expect("kept").game));
}

#[test]
fn keeps_the_opened_host_of_a_menu_whose_start_was_stopped() {
  let mut server: GameServer<()> = create_server(hosted_tree("host-stopped", &[]));

  server.open_host();
  start(&mut server);
  server.stop();
  assert!(matches!(server.take_notices().as_slice(), [GameServerNotice::Stopped]));

  assert_eq!(wait_host(&mut server), Ok(()));
}

#[test]
fn opens_the_host_of_a_shown_run_stopped_before_its_first_game_built_one() {
  let mut server: GameServer<ShownParts> = create_server(hosted_tree("host-launch", &[]));

  start(&mut server);
  server.apply(GameServerEffect::Stop);
  assert!(matches!(server.take_notices().as_slice(), [GameServerNotice::Stopped]));

  assert_eq!(wait_host(&mut server), Ok(()));
}

#[test]
fn tells_why_the_host_did_not_open_and_leaves_the_next_try_to_a_start() {
  let mut server: GameServer<()> = server();

  server.open_host();

  let failure: String = wait_host(&mut server).expect_err("no tree");

  assert!(failure.starts_with("The game's tree did not open: "), "{failure}");
  assert!(server.get_host().is_none());

  start(&mut server);
  assert_eq!(server.get_stage(), GameFlowStage::Loading);
}

#[test]
fn makes_a_request_of_the_runs_tree_and_mode_for_a_new_game() {
  let request: GameLoadRequest = server::<()>().create_request(GameLoadSource::New(options()));

  assert_eq!(request.tree, missing_tree());
  assert_eq!(request.game, GameLoadSource::New(options()));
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

  // A release while the game opens has no effect.
  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Loading);

  let failure: String = wait_failure(&mut server);

  assert!(failure.starts_with("The game did not start: "));
  assert_eq!(server.get_stage(), GameFlowStage::Menu, "a failed load holds nothing");
  // The failed stage must not stay running.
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
  assert!(server.apply(GameServerEffect::Start { options: options() }).is_none());
  assert_eq!(server.get_stage(), GameFlowStage::Loading);
}

#[test]
fn refuses_to_travel_unless_the_game_is_settled() {
  let mut server: GameServer<()> = server();
  let refusal = |server: &mut GameServer<()>| server.travel("hilltop").expect_err("refused").to_string();

  assert!(refusal(&mut server).contains("a level changes only in a game played, with no load running"));

  start(&mut server);

  assert!(
    refusal(&mut server).contains("a level changes only in a game played"),
    "a game loading moves nowhere"
  );
  assert_eq!(server.get_stage(), GameFlowStage::Loading);
}

#[test]
fn preloads_a_level_beside_the_game_played_holding_neither_the_game_nor_its_loop() {
  let mut idle: GameServer<()> = server();

  assert!(
    idle
      .preload("hilltop")
      .expect_err("refused")
      .to_string()
      .contains("no game runs to preload a level for")
  );

  let mut server: GameServer<ShownParts> = create_played_server("preload");

  server.preload("hilltop").expect("a played game preloads");

  assert!(server.take_notices().is_empty(), "a preload is no load");
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  assert!(!simulation(&server).get_pace().is_held_by(GamePauseReason::LOAD));

  server.travel("hilltop").expect("a game preloading travels");
}

#[test]
fn holds_a_travel_and_its_loop_until_it_settles_or_fails() {
  let mut server: GameServer<ShownParts> = create_played_server("travel-hold");

  server.travel("hilltop").expect("a settled game travels");

  let load: GameLoadId = match server.take_notices().as_slice() {
    [
      GameServerNotice::Loading {
        load,
        kind: GameLoadKind::Travel,
        name,
        ..
      },
    ] => {
      assert_eq!(name, "hilltop");

      *load
    }
    _ => panic!("a travel is told as one load"),
  };

  assert_eq!(server.get_stage(), GameFlowStage::Loading);
  assert!(server.travel("hilltop").is_err(), "a travel running refuses another");
  wait_load_pause(&server, true);

  // A release while the level reads has no effect.
  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Loading);

  // The tree has no such level, so the game stays on its own and its loop is released.
  let failure: String = wait_failure(&mut server);

  assert!(failure.starts_with("The level did not load: "), "{failure}");
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  assert_eq!(simulation(&server).get_level(), "shore");
  wait_load_pause(&server, false);
}

#[test]
fn tells_the_rules_the_running_game_is_played_by() {
  let rules: GameRules = choose_presets(&[("gameplay", "master")]);
  let server: GameServer<ShownParts> = create_played_server_with("rules", &[], |session| {
    session.state.rules.clone_from(&rules);
  });
  let deadline: Instant = Instant::now() + WAIT;

  while simulation(&server).get_rules().is_none() {
    assert!(Instant::now() < deadline, "the loop never published the rules");
    std::thread::sleep(Duration::from_millis(1));
  }

  assert_eq!(simulation(&server).get_rules(), Some(rules));
}

#[test]
fn holds_an_opened_game_at_its_first_tick_until_its_view_releases_it() {
  let mut server: GameServer<ShownParts> = create_played_server("open-hold");

  server.stop();
  server.take_notices();

  let (load, _) = start(&mut server);
  let opened: GameOpenedSession<ShownParts> = create_opened_session(&server, |_| {});

  server.open(opened).expect("the loop starts");

  assert_eq!(server.get_stage(), GameFlowStage::Loading, "its view still shows it");
  assert_eq!(
    simulation(&server).get_pace(),
    LoopPace::Paused {
      tick: 1,
      holds: vec![GamePauseReason::LOAD],
    },
    "only the tick that puts its objects online ran"
  );

  server.release(load);
  wait_load_pause(&server, false);

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
}

#[test]
fn leaves_an_opened_game_with_no_view_running() {
  let mut server: GameServer<()> = create_played_server("open-no-view");

  server.stop();
  server.take_notices();

  start(&mut server);

  let opened: GameOpenedSession<()> = create_opened_session(&server, |_| {});

  server.open(opened).expect("the loop starts");

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  assert_eq!(simulation(&server).get_pace(), LoopPace::Running);
}

#[test]
fn steps_a_game_started_held_once_so_its_level_stands_and_holds_it_there() {
  let server: GameServer<ShownParts> = create_played_server_with("held-start", &[], |session| {
    assert!(!session.state.has_begun(), "a new game begins at its first step");
    session.loop_session.paused_by = vec![GamePauseReason::DEVELOPER];
  });
  let deadline: Instant = Instant::now() + WAIT;

  while simulation(&server).get_pace()
    != (LoopPace::Paused {
      tick: 1,
      holds: vec![GamePauseReason::DEVELOPER],
    })
  {
    assert!(Instant::now() < deadline, "the held start never stepped its first tick");
    std::thread::sleep(Duration::from_millis(1));
  }

  let latest: Arc<LoopFrame<GameFrame>> = simulation(&server).get_latest().expect("the step published a frame");

  assert_eq!(latest.tick, 1);
}
