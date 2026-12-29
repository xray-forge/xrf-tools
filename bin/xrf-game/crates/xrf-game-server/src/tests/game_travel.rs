//! Travels of the running game, seamless or under a load.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_graph::GamePatrols;
use xrf_game_loop::{LoopPace, LoopPauseReason, LoopStepper};
use xrf_game_state::{GameDefinitions, GamePauseReason, GameState};
use xrf_job::parallel::ThreadPool;
use xrf_job::testing::create_test_pool;

use crate::fixtures::fixture_game_server::create_played_server_with;
use crate::fixtures::fixture_server::WAIT;
use crate::flow::game_flow_stage::GameFlowStage;
use crate::flow::game_server::GameServer;
use crate::flow::game_server_notice::GameServerNotice;
use crate::flow::game_simulation::GameSimulation;
use crate::host::game_configs::GameConfigs;
use crate::host::game_file_system::GameFileSystem;
use crate::host::game_host::GameHost;
use crate::level::game_level::GameLevel;
use crate::load::game_load_id::GameLoadId;
use crate::load::game_load_kind::GameLoadKind;
use crate::load::game_load_parts::GameLoadParts;
use crate::tests::fixtures::{ShownParts, wait_load_pause};
use crate::tests::session::fixtures::level_files;

/// Locked by a test while `hilltop` must not be read ([`GatedParts`]).
static HILLTOP_GATE: Mutex<()> = Mutex::new(());

struct GatedParts;

impl GameLoadParts for GatedParts {
  const HAS_VIEW: bool = false;

  type Host = ();
  type Picture = ();
  type Start = ();
  type Level = ();

  fn read_host(_: &GameFileSystem, _: &GameConfigs, _: &GameDefinitions) -> XrfResult<Self::Host> {
    Ok(())
  }

  fn read_picture(_: &GameFileSystem, _: &str, _: u64) -> Option<Self::Picture> {
    None
  }

  fn read_start(_: &GameHost) -> XrfResult<Self::Start> {
    Ok(())
  }

  fn read_level(_: &Self::Host, _: &GameFileSystem, level: &GameLevel, _: &ThreadPool) -> Self::Level {
    if level.get_snapshot().source.get_label().ends_with("hilltop") {
      drop(HILLTOP_GATE.lock().unwrap_or_else(PoisonError::into_inner));
    }
  }
}

fn simulation<P: GameLoadParts>(server: &GameServer<P>) -> &GameSimulation {
  server.get_simulation().expect("a game runs")
}

fn pause<P: GameLoadParts>(server: &GameServer<P>, reason: LoopPauseReason) -> LoopPace {
  simulation(server)
    .get_loop()
    .pause(reason)
    .recv_timeout(WAIT)
    .expect("the loop pauses")
    .pace
}

fn read_patrols<P: GameLoadParts>(server: &GameServer<P>) -> Arc<GamePatrols> {
  simulation(server)
    .get_loop()
    .snapshot(|stepper: &LoopStepper<GameState>| Arc::clone(&stepper.get_state().level.contents.patrols))
    .recv_timeout(WAIT)
    .expect("the loop answers")
}

fn get_paused_tick(pace: &LoopPace) -> u64 {
  match pace {
    LoopPace::Paused { tick, .. } => *tick,
    _ => panic!("the loop stands still: {pace:?}"),
  }
}

fn wait_notices<P: GameLoadParts>(
  server: &mut GameServer<P>,
  is_awaited: impl Fn(&GameServerNotice<P>) -> bool,
) -> Vec<GameServerNotice<P>> {
  let deadline: Instant = Instant::now() + WAIT;
  let mut told: Vec<GameServerNotice<P>> = Vec::new();

  loop {
    told.extend(server.take_notices());

    if told.iter().any(&is_awaited) {
      return told;
    }

    assert!(Instant::now() < deadline, "the server never told it");
    server.wait(Duration::from_millis(50));
    server.pump().expect("the game runs on");
  }
}

#[test]
fn travels_seamlessly_to_a_level_still_held_the_loop_playing_on_and_the_view_told_first() {
  const WALK: &str = "[patrol.hilltop.walk]\npoints.1.position = 0, 0, 0\n";

  let files: Vec<(&str, Vec<u8>)> = level_files()
    .into_iter()
    .chain([("definitions/levels/hilltop/patrols.ltx", WALK.as_bytes().to_vec())])
    .collect();
  let mut server: GameServer<ShownParts> = create_played_server_with("seamless-travel", &files, |_| {});
  let host: Arc<GameHost> = Arc::clone(simulation(&server).get_levels().get_host());
  let held: GameLevel = GameLevel::open(&host, "hilltop", &create_test_pool(1)).expect("the level opens");

  server.travel("hilltop").expect("a settled game travels");

  let load: GameLoadId = match server.take_notices().as_slice() {
    [
      GameServerNotice::Loading {
        load,
        kind: GameLoadKind::SeamlessTravel,
        ..
      },
    ] => *load,
    _ => panic!("a travel to a level held is told as one seamless load"),
  };
  let deadline: Instant = Instant::now() + WAIT;
  let mut told: Vec<&str> = Vec::new();

  while !told.contains(&"entered") {
    assert!(
      !simulation(&server).get_pace().is_held_by(GamePauseReason::LOAD),
      "a seamless travel never holds the loop"
    );
    assert_eq!(
      server.get_stage(),
      GameFlowStage::Playing,
      "the player plays on while it crosses"
    );
    server.wait(WAIT);
    server.pump().expect("the game runs on");

    for notice in server.take_notices() {
      match notice {
        GameServerNotice::Entering => told.push("entering"),
        GameServerNotice::Entered(_) => told.push("entered"),
        GameServerNotice::Failed { failure, .. } => panic!("{failure}"),
        _ => {}
      }
    }

    assert!(Instant::now() < deadline, "the level was never entered");
  }

  assert_eq!(
    told,
    ["entering", "entered"],
    "the view is told before the loop takes the level"
  );
  assert_eq!(simulation(&server).get_level(), "hilltop");
  assert!(
    read_patrols(&server).get("walk").is_some(),
    "the level comes with its patrols"
  );
  assert_eq!(
    server.get_stage(),
    GameFlowStage::Playing,
    "its view has not released it"
  );
  assert!(server.is_loading());

  server.release(load);

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  assert!(!server.is_loading());
  drop(held);
}

/// The game runs during a seamless travel, but the travel still counts as a load.
#[test]
fn refuses_a_travel_while_a_seamless_one_runs() {
  let mut server: GameServer<ShownParts> = create_played_server_with("seamless-refusal", &level_files(), |_| {});
  let host: Arc<GameHost> = Arc::clone(simulation(&server).get_levels().get_host());
  let held: GameLevel = GameLevel::open(&host, "hilltop", &create_test_pool(1)).expect("the level opens");

  server.travel("hilltop").expect("a settled game travels");

  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  assert!(
    server
      .travel("shore")
      .expect_err("refused")
      .to_string()
      .contains("a level changes only in a game played, with no load running")
  );
  drop(held);
}

#[test]
fn holds_the_game_for_a_travel_to_a_level_still_preloading_and_reads_it_once() {
  const BARREL: &str = "[placement.hilltop.barrel]\nentity = barrel\nposition = 0, 0, 0\nvisual = barrel\n";

  let files: Vec<(&str, Vec<u8>)> = level_files()
    .into_iter()
    .chain([
      ("definitions/barrel.ltx", b"[entity.barrel]\n".to_vec()),
      ("definitions/levels/hilltop/placements.ltx", BARREL.as_bytes().to_vec()),
    ])
    .collect();
  let mut server: GameServer<GatedParts> = create_played_server_with("preloading-travel", &files, |_| {});
  let gate: MutexGuard<'_, ()> = HILLTOP_GATE.lock().unwrap_or_else(PoisonError::into_inner);

  server.preload("hilltop").expect("a played game preloads");
  server.travel("hilltop").expect("a settled game travels");
  server
    .preload("hilltop")
    .expect("a level travelled to is asked for again");

  assert!(matches!(
    server.take_notices().as_slice(),
    [GameServerNotice::Loading {
      kind: GameLoadKind::Travel,
      ..
    }]
  ));
  assert_eq!(server.get_stage(), GameFlowStage::Loading);
  wait_load_pause(&server, true);
  assert!(server.travel("shore").is_err(), "the load is not cut short");

  drop(gate);

  let told: Vec<&str> = wait_notices(&mut server, |notice| matches!(notice, GameServerNotice::Entered(_)))
    .iter()
    .map(|notice| match notice {
      GameServerNotice::Preloaded(preloaded) => {
        assert_eq!(preloaded.placements.len(), 1, "it comes with the objects of its own");

        "preloaded"
      }
      GameServerNotice::Entered(_) => "entered",
      _ => "other",
    })
    .collect();

  assert_eq!(told, ["preloaded", "entered"]);
  assert_eq!(simulation(&server).get_level(), "hilltop");
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  wait_load_pause(&server, false);
}

/// A failed preload does not refuse the travel, which reads the level itself and fails for its own reason.
#[test]
fn reads_a_level_travelled_to_whose_preload_failed() {
  let mut server: GameServer<GatedParts> = create_played_server_with("preloading-failed", &level_files(), |_| {});

  server.preload("cavern").expect("a played game preloads");
  server.travel("cavern").expect("a settled game travels");

  let told: Vec<GameServerNotice<GatedParts>> =
    wait_notices(&mut server, |notice| matches!(notice, GameServerNotice::Failed { .. }));

  assert!(matches!(
    told.last(),
    Some(GameServerNotice::Failed {
      kind: GameLoadKind::Travel,
      ..
    })
  ));
  assert_eq!(simulation(&server).get_level(), "shore");
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  wait_load_pause(&server, false);
}

/// The loop steps one tick under the hold to enter the level, and the hold stays.
#[test]
fn travels_seamlessly_under_a_persons_hold_which_stands_after_it() {
  for (name, reason, is_held_first) in [
    ("menu", GamePauseReason::MENU, true),
    ("developer", GamePauseReason::DEVELOPER, true),
    ("late", GamePauseReason::MENU, false),
  ] {
    let mut server: GameServer<ShownParts> =
      create_played_server_with(&format!("seamless-held-{name}"), &level_files(), |_| {});
    let host: Arc<GameHost> = Arc::clone(simulation(&server).get_levels().get_host());
    let held: GameLevel = GameLevel::open(&host, "hilltop", &create_test_pool(1)).expect("the level opens");
    let mut pace: Option<LoopPace> = is_held_first.then(|| pause(&server, reason));

    server.travel("hilltop").expect("a held game travels");

    let deadline: Instant = Instant::now() + WAIT;

    while simulation(&server).get_level() != "hilltop" {
      assert!(Instant::now() < deadline, "{name}: the level was never entered");
      server.wait(Duration::from_millis(50));
      server.pump().expect("the game runs on");

      for notice in server.take_notices() {
        match notice {
          GameServerNotice::Loading { load, .. } => server.release(load),
          GameServerNotice::Entering if !is_held_first => pace = Some(pause(&server, reason)),
          GameServerNotice::Failed { failure, .. } => panic!("{name}: {failure}"),
          _ => {}
        }
      }
    }

    assert_eq!(server.get_stage(), GameFlowStage::Playing, "{name}");
    // The loop answers this after it took the travel's commands.
    simulation(&server)
      .get_loop()
      .snapshot(|_| ())
      .recv_timeout(WAIT)
      .expect("the loop answers");
    assert_eq!(
      simulation(&server).get_pace(),
      LoopPace::Paused {
        tick: get_paused_tick(&pace.expect("the loop was held")) + 1,
        holds: vec![reason],
      },
      "{name}"
    );
    drop(held);
  }
}
