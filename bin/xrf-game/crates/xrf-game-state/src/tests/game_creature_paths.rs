//! Walks a crowd whose creatures wait for their ways to be searched and make way for others.

use xrf_game_navigation::{MoveStatus, PatrolCommand, PatrolRouteType};
use xrf_game_objects::{ObjectId, ObjectPlace, TeleportCause};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{PATROL, STALKERS, navigation_grid_over, patrol_state};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Lists every stalker of the state.
fn list_stalkers() -> impl Iterator<Item = ObjectId> {
  (0..u32::from(STALKERS)).map(ObjectId::of_index)
}

/// Creates the patrol state with every stalker online behind a wall that parts them from the patrol but for one end.
fn crowd_state() -> GameState {
  let mut state: GameState = patrol_state();

  state.level.navigation_grid = Some(navigation_grid_over(|column, row| {
    (row != 15 || column == 0).then_some(0)
  }));

  for id in list_stalkers() {
    let index: u32 = id.get_raw() as u32;
    let place: ObjectPlace = state.world.objects.get_place(id).expect("a place");

    state.world.objects.bring_online(id, 0);
    state.world.objects.teleport_to(
      id,
      ObjectPlace {
        position: Vec3::new((index % 10) as f32 - 4.0, 0.0, 45.0 + (index / 10) as f32),
        level_vertex: None,
        ..place
      },
      TeleportCause::Pose,
    );
  }

  state
}

/// Counts the stalkers waiting for a leg of their way.
fn count_waiting(stepper: &SyncTestStepper) -> usize {
  stepper
    .get_state()
    .world
    .stores
    .navigation
    .paths
    .iter()
    .filter(|(_, path)| path.leg_request.is_some())
    .count()
}

#[test]
fn a_crowd_whose_ways_wait_to_be_searched_all_set_off() {
  let (mut stepper, ()): (SyncTestStepper, ()) = SyncTestStepper::new_in_any_order(|| (crowd_state(), ()));

  stepper.step(list_stalkers().map(|id| {
    GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Follow {
      object: id.get_raw(),
      patrol: String::from(PATROL),
      route_type: PatrolRouteType::Continue,
    }))
  }));

  // A tick searches a set number of nodes, so some have their way and others wait for it.
  let waiting: usize = count_waiting(&stepper);

  assert!(waiting > 10 && waiting < usize::from(STALKERS) - 5, "{waiting} waiting");

  stepper.run([], 200);

  assert_eq!(count_waiting(&stepper), 0);
  assert!(
    stepper
      .get_state()
      .world
      .stores
      .navigation
      .paths
      .iter()
      .all(|(_, path)| path.status != MoveStatus::Failed)
  );
}

#[test]
fn creatures_in_the_way_of_a_crowd_make_way() {
  let (mut stepper, ()): (SyncTestStepper, ()) = SyncTestStepper::new_in_any_order(|| (crowd_state(), ()));
  let followers = list_stalkers().filter(|id| id.get_raw() / 10 % 2 == 1);

  stepper.step(followers.map(|id| {
    GameCommand::World(GameWorldCommand::Patrol(PatrolCommand::Follow {
      object: id.get_raw(),
      patrol: String::from(PATROL),
      route_type: PatrolRouteType::Continue,
    }))
  }));

  // Every other row stands where it was put, in the way of those that walk.
  let count_giving = |stepper: &SyncTestStepper| stepper.get_state().world.stores.navigation.give_ways.len();

  for _ in 0..1_000 {
    if count_giving(&stepper) > 0 {
      break;
    }

    stepper.step([]);
  }

  assert!(count_giving(&stepper) > 0, "somebody was asked aside");
  stepper.run([], 200);
}
