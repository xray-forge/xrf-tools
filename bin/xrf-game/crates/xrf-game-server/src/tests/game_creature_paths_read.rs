use std::time::Duration;

use serde_json::Value;
use xrf_game_behaviour::{CreatureMemory, Sense, Stimulus};
use xrf_game_loop::LoopStepper;
use xrf_game_navigation::{GiveWay, MoveGoal, PathProgress};
use xrf_game_objects::ObjectId;
use xrf_game_state::fixtures::fixture_states::{follow_patrol, patrol_state, player_id};
use xrf_game_state::{GameCommand, GameState, GameWorldCommand};
use xrf_math::glam::Vec3;

use crate::read::game_read::GameRead;
use crate::read::paths::game_creature_path::GameCreaturePath;
use crate::read::paths::game_creature_path_state::GameCreaturePathState;
use crate::read::paths::game_creature_paths_read::GameCreaturePathsRead;
use crate::read::paths::game_creature_paths_report::GameCreaturePathsReport;

/// Creates the patrol field a second after a stalker was sent along its patrol.
fn walking() -> LoopStepper<GameState> {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), patrol_state());

  stepper
    .step([GameCommand::World(GameWorldCommand::Patrol(follow_patrol()))])
    .expect("a step");

  for _ in 0..99 {
    stepper.step([]).expect("a step");
  }

  stepper
}

/// Reads the one creature on its way.
fn read_one(stepper: &LoopStepper<GameState>) -> (GameCreaturePathsReport, GameCreaturePath) {
  let report: GameCreaturePathsReport = GameCreaturePathsRead::PANEL.read(stepper);
  let [path] = report.nearest.as_slice() else {
    panic!("one creature walks: {:?}", report.nearest);
  };
  let path: GameCreaturePath = path.clone();

  (report, path)
}

#[test]
fn reads_a_walker_with_who_sends_it_its_way_and_how_fast_it_goes() {
  let stepper: LoopStepper<GameState> = walking();
  let (report, path): (GameCreaturePathsReport, GameCreaturePath) = read_one(&stepper);

  assert_eq!(report.walking, 1);
  assert_eq!(
    report.describe()[0],
    "1 walking, 0 held, 0 searching, 0 blocked, 0 arrived, 0 failed"
  );
  assert_eq!(report.describe()[2], "no search waiting");
  assert_eq!(
    (path.source, path.state),
    (Some("patrol"), GameCreaturePathState::Walking)
  );
  assert!(path.speed_m_per_s > 0.5 && path.speed_m_per_s <= path.asked_speed_m_per_s + 0.01);
  assert_eq!(path.way.first().map(Vec3::to_array), Some(path.position_m));
  assert!(path.left_m.is_some_and(|left| left > 0.0));
  assert_eq!((path.blocked_ticks, path.gives_way_to), (None, None));

  let written: Value = serde_json::to_value(&report).expect("written");

  assert_eq!(written["nearest"][0]["state"], "walking");
  assert_eq!(written["nearest"][0]["blockedTicks"], Value::Null);
  assert!(written["nearest"][0]["askedSpeedMPerS"].is_number() && written["longestWaitTicks"].is_u64());
}

#[test]
fn reads_one_blocked_with_how_long_and_whom_it_makes_way_for() {
  let mut stepper: LoopStepper<GameState> = walking();
  let (_, walker): (GameCreaturePathsReport, GameCreaturePath) = read_one(&stepper);
  let id: ObjectId = walker.id;

  stepper
    .restore(200, |state: &mut GameState| {
      let navigation = &mut state.world.stores.navigation;
      let mut path = navigation.paths.get_mut(id, 200).expect("a path");
      let goal = path.goal;

      path.progress = Some(PathProgress {
        position: Vec3::from_array(walker.position_m),
        since: 80,
      });
      navigation.give_ways.insert(
        id,
        GiveWay {
          goal,
          until: 300,
          rank: player_id(),
        },
        200,
      );

      Ok(())
    })
    .expect("restored");

  let (report, path): (GameCreaturePathsReport, GameCreaturePath) = read_one(&stepper);

  assert_eq!((report.blocked, report.giving_way), (1, 1));
  assert_eq!(
    (path.state, path.blocked_ticks),
    (GameCreaturePathState::Blocked, Some(120))
  );
  assert_eq!(
    (path.source, path.gives_way_to),
    (Some("give way"), Some(player_id().get_raw()))
  );
}

#[test]
fn reads_one_a_hit_holds_as_held_and_names_nobody_for_one_making_way_in_its_own_place() {
  let mut stepper: LoopStepper<GameState> = walking();
  let (_, walker): (GameCreaturePathsReport, GameCreaturePath) = read_one(&stepper);
  let id: ObjectId = walker.id;

  stepper
    .restore(200, |state: &mut GameState| {
      let goal: MoveGoal = state.world.stores.navigation.paths.get(id).expect("a path").goal;

      state.world.stores.navigation.give_ways.insert(
        id,
        GiveWay {
          goal,
          until: 300,
          rank: id,
        },
        200,
      );
      state.world.stores.memories.insert(
        id,
        CreatureMemory {
          stimuli: vec![Stimulus {
            subject: player_id(),
            sense: Sense::Hit,
            tick: 199,
            position: Vec3::ZERO,
            strength: 0.1,
          }],
        },
        200,
      );

      Ok(())
    })
    .expect("restored");

  let (report, path): (GameCreaturePathsReport, GameCreaturePath) = read_one(&stepper);

  assert_eq!((report.held, report.walking), (1, 0));
  assert_eq!((path.state, path.source), (GameCreaturePathState::Held, None));
  assert_eq!(path.gives_way_to, None);
}
