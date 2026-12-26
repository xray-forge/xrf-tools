//! Knocks creatures and the player off their feet through the whole game: they fall, lie, get up and go on.

use std::sync::Arc;

use xrf_game_ballistics::{BodyRayHit, BulletTargets};
use xrf_game_movement::{Knockdown, MovementMode, Mover};
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_math::glam::{Mat4, Vec3};

use crate::fixtures::fixture_falls::{PLAYER, WALKER, fall_state, fallen_stepper, knock_down};
use crate::fixtures::fixture_states::{player_id, walker_id};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::state::game_command::GameCommand;
use crate::state::game_launch_error::GameLaunchError;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Ticks a creature is down for at most here: ten seconds.
const MOST_TICKS: usize = 1000;

fn mode(stepper: &SyncTestStepper, id: ObjectId) -> Option<MovementMode> {
  stepper.get_state().world.stores.movers.get(id).map(Mover::get_mode)
}

fn down(stepper: &SyncTestStepper, id: ObjectId) -> Option<&Knockdown> {
  stepper.get_state().world.stores.knockdowns.get(id)
}

fn feet(state: &GameState, id: ObjectId) -> Vec3 {
  state.world.objects.get_place(id).expect("a place").position
}

/// Steps until `is_done`.
fn step_until(stepper: &mut SyncTestStepper, is_done: impl Fn(&SyncTestStepper) -> bool) {
  for _ in 0..MOST_TICKS {
    if is_done(stepper) {
      return;
    }

    stepper.step([]);
  }

  panic!("not done in {MOST_TICKS} ticks");
}

fn is_lying(stepper: &SyncTestStepper, id: ObjectId) -> bool {
  down(stepper, id).is_some_and(|down| !down.is_falling() && !down.is_rising())
}

#[test]
fn a_creature_falls_lies_out_of_the_way_and_goes_on_from_where_it_got_up() {
  let mut stepper: SyncTestStepper = fallen_stepper();

  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::Down));
  assert!(
    stepper
      .get_state()
      .world
      .stores
      .animation
      .motions
      .get(walker_id())
      .is_some()
  );

  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));
  stepper.step([]);

  let state: &GameState = stepper.get_state();

  assert!(
    state
      .level
      .obstacles
      .find(walker_id())
      .is_none_or(|entry| entry.obstacle.is_none())
  );
  assert!(feet(state, walker_id()).distance(WALKER) > 0.3);

  step_until(&mut stepper, |stepper| down(stepper, walker_id()).is_none());
  stepper.step([]);
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::NavWalk));
  assert!(
    stepper
      .get_state()
      .level
      .obstacles
      .find(walker_id())
      .is_some_and(|entry| entry.obstacle.is_some())
  );
}

#[test]
fn bullets_meet_a_body_where_it_lies() {
  let mut stepper: SyncTestStepper = fallen_stepper();
  let bones = |stepper: &SyncTestStepper| stepper.get_state().find_fallen_bones(walker_id()).expect("bones");

  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));

  let spine: Vec3 = bones(&stepper)[1].w_axis.truncate();
  let hits: Vec<BodyRayHit> =
    stepper
      .get_state()
      .lend_bodies()
      .cast_ray(spine + Vec3::Y * 2.0, Vec3::NEG_Y * 3.0, None);

  assert!(spine.y < 0.5, "its spine lies: {spine}");
  assert!(hits.iter().any(|hit| hit.target.object == walker_id()), "{hits:?}");
}

#[test]
fn a_frame_carries_the_bones_of_those_down_alone_and_shares_those_that_lie() {
  let mut stepper: SyncTestStepper = fallen_stepper();
  let bones = |stepper: &SyncTestStepper, id: ObjectId| {
    stepper
      .get_frame()
      .state
      .poses
      .iter()
      .find(|pose| pose.id == id)
      .and_then(|pose| pose.bones.clone())
  };

  assert!(bones(&stepper, player_id()).is_none());
  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));

  let lain = bones(&stepper, walker_id()).expect("bones");

  stepper.step([]);
  assert!(Arc::ptr_eq(&lain, &bones(&stepper, walker_id()).expect("bones")));
}

#[test]
fn the_dead_fall_once_and_lie_as_they_fell_offline_and_back() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(fall_state);

  stepper.step([]);
  stepper.edit(|state, _| {
    state
      .world
      .objects
      .set_creature(walker_id(), ObjectCreature { health: 0.0 });
  });
  stepper.step([]);
  assert!(down(&stepper, walker_id()).is_some_and(Knockdown::is_falling));
  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));

  let lain: Knockdown = down(&stepper, walker_id()).expect("it lies").clone();
  let bones: Vec<Mat4> = stepper
    .get_state()
    .find_fallen_bones(walker_id())
    .expect("bones")
    .to_vec();

  stepper.edit(|state, _| {
    state.world.objects.take_offline(walker_id());
  });
  stepper.step([]);
  assert_eq!(down(&stepper, walker_id()), Some(&lain));
  assert_eq!(mode(&stepper, walker_id()), None);

  stepper.edit(|state, tick| {
    state.world.objects.bring_online(walker_id(), tick);
  });

  stepper.run([], 200);

  assert_eq!(down(&stepper, walker_id()), Some(&lain));
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::Down));
  assert_eq!(
    &*stepper.get_state().find_fallen_bones(walker_id()).expect("bones"),
    &bones[..]
  );
}

#[test]
fn the_player_falls_with_its_eye_and_a_new_pose_or_flight_stands_it_at_once() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(fall_state);
  let eye = |stepper: &SyncTestStepper| {
    stepper
      .get_state()
      .world
      .stores
      .character_bodies
      .get(player_id())
      .expect("a body")
      .get_camera()
      .position
  };

  stepper.step([]);
  stepper.step([knock_down(player_id())]);
  assert_eq!(mode(&stepper, player_id()), Some(MovementMode::Down));
  step_until(&mut stepper, |stepper| is_lying(stepper, player_id()));
  assert!(eye(&stepper).y < 0.9, "{}", eye(&stepper));
  assert!(eye(&stepper).distance(PLAYER) < 6.0);

  stepper.step([GameCommand::World(GameWorldCommand::Noclip)]);
  assert_eq!(mode(&stepper, player_id()), Some(MovementMode::Fly));
  assert!(down(&stepper, player_id()).is_none());
}

#[test]
fn refuses_to_knock_down_or_stagger_what_nothing_moves() {
  let mut state: GameState = fall_state();

  assert_eq!(state.stagger(9_999), Err(GameLaunchError::NoMover { creature: 9_999 }));

  let player: u64 = state.world.player.get_raw();

  assert_eq!(
    state.stagger(player),
    Err(GameLaunchError::NeverStaggers { creature: player })
  );
  assert!(state.world.stores.requests.is_empty());
}

#[test]
fn two_fall_together_and_both_get_up() {
  let mut stepper: SyncTestStepper = fallen_stepper();

  stepper.step([knock_down(player_id())]);
  assert!([walker_id(), player_id()].map(|id| down(&stepper, id).is_some()) == [true; 2]);
  step_until(&mut stepper, |stepper| {
    [walker_id(), player_id()].map(|id| down(stepper, id).is_none()) == [true; 2]
  });
}
