//! Travels of the game played: seamlessly to a level held, the loop playing on or held by a person's pause, and under a
//! load of its own to a level still preloading.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use xrf_error::XrfResult;
use xrf_game_loop::{LoopPace, LoopPauseReason};
use xrf_game_state::{GameDefinitions, GamePauseReason, GameSpawnStart};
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

/// Held by a test for as long as `hilltop` must not be read ([`GatedParts`]).
static HILLTOP_GATE: Mutex<()> = Mutex::new(());

/// Parts of a run showing no load, whose read of `hilltop` ends only once [`HILLTOP_GATE`] is free.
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

  fn read_start(_: &GameHost, _: &GameSpawnStart) -> XrfResult<Self::Start> {
    Ok(())
  }

  fn read_level(_: &Self::Host, _: &GameFileSystem, level: &GameLevel, _: &ThreadPool) -> Self::Level {
    if level.get_snapshot().source.get_label().ends_with("hilltop") {
      drop(HILLTOP_GATE.lock().unwrap_or_else(PoisonError::into_inner));
    }
  }
}

/// Returns `server`'s running game.
fn simulation<P: GameLoadParts>(server: &GameServer<P>) -> &GameSimulation {
  server.get_simulation().expect("a game runs")
}

/// Holds `server`'s loop for `reason`, returning the pace it stands at.
fn pause<P: GameLoadParts>(server: &GameServer<P>, reason: LoopPauseReason) -> LoopPace {
  simulation(server)
    .get_loop()
    .pause(reason)
    .recv_timeout(WAIT)
    .expect("the loop pauses")
    .pace
}

/// Returns the tick a loop at `pace` stands at.
fn get_paused_tick(pace: &LoopPace) -> u64 {
  match pace {
    LoopPace::Paused { tick, .. } => *tick,
    _ => panic!("the loop stands still: {pace:?}"),
  }
}

/// Pumps `server` until it tells a notice `is_awaited` takes, returning every notice told, that one's pump the last.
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
  let mut server: GameServer<ShownParts> = create_played_server_with("seamless-travel", &level_files(), |_| {});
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

/// The game is played while it crosses, yet the crossing is a load still, which another travel would cut short.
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

/// The level has no scene to show yet, so the game stands under the loading view from the travel on, and the level its
/// preload reads is not read beside it.
#[test]
fn holds_the_game_for_a_travel_to_a_level_still_preloading_and_reads_it_once() {
  let mut server: GameServer<GatedParts> = create_played_server_with("preloading-travel", &level_files(), |_| {});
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
      GameServerNotice::Preloaded(_) => "preloaded",
      GameServerNotice::Entered(_) => "entered",
      _ => "other",
    })
    .collect();

  assert_eq!(told, ["preloaded", "entered"]);
  assert_eq!(simulation(&server).get_level(), "hilltop");
  assert_eq!(server.get_stage(), GameFlowStage::Playing);
  wait_load_pause(&server, false);
}

/// A preload that does not read is no reason to stay: the travel reads the level itself, and fails for its own reason.
#[test]
fn reads_a_level_travelled_to_whose_preload_failed() {
  let mut server: GameServer<GatedParts> = create_played_server_with("preloading-failed", &level_files(), |_| {});

  // The tree has no such level.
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

/// A menu or a developer's pause open over the game, taken before the travel or once the view covers it: the level is
/// entered at one tick stepped under the hold, which then stands alone.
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
    // Answered once the loop took what the travel asked of it.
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
