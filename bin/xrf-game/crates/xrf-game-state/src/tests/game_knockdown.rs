//! Knocks creatures and the player off their feet through the whole game: they fall, lie, get up and go on.

use std::sync::Arc;

use xrf_game_ballistics::{BodyRayHit, BulletTargets};
use xrf_game_loop::LoopStepper;
use xrf_game_movement::{Knockdown, MovementMode, Mover};
use xrf_game_objects::{ObjectCreature, ObjectId};
use xrf_math::glam::{Mat4, Vec3};

use crate::fixtures::fixture_falls::{PLAYER, WALKER, fall_state, fallen_stepper, knock_down};
use crate::fixtures::fixture_states::{STEP, player_id, reload, walker_id};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_launch_error::GameLaunchError;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Ticks a creature is down for at most here: ten seconds.
const MOST_TICKS: usize = 1000;

fn mode(stepper: &LoopStepper<GameState>, id: ObjectId) -> Option<MovementMode> {
  stepper.get_state().world.stores.movers.get(id).map(Mover::get_mode)
}

fn down(stepper: &LoopStepper<GameState>, id: ObjectId) -> Option<&Knockdown> {
  stepper.get_state().world.stores.knockdowns.get(id)
}

fn feet(state: &GameState, id: ObjectId) -> Vec3 {
  state.world.objects.get_place(id).expect("a place").position
}

/// Steps until `is_done`.
fn step_until(stepper: &mut LoopStepper<GameState>, is_done: impl Fn(&LoopStepper<GameState>) -> bool) {
  for _ in 0..MOST_TICKS {
    if is_done(stepper) {
      return;
    }

    stepper.step([]).expect("a step");
  }

  panic!("not done in {MOST_TICKS} ticks");
}

/// Changes the state between two ticks.
fn edit(stepper: &mut LoopStepper<GameState>, change: impl FnOnce(&mut GameState, u64)) {
  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |state| {
      change(state, tick);

      Ok(())
    })
    .expect("changed");
}

fn is_lying(stepper: &LoopStepper<GameState>, id: ObjectId) -> bool {
  down(stepper, id).is_some_and(|down| !down.is_falling() && !down.is_rising())
}

#[test]
fn a_creature_falls_lies_out_of_the_way_and_goes_on_from_where_it_got_up() {
  let mut stepper: LoopStepper<GameState> = fallen_stepper();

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
  stepper.step([]).expect("a step");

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
  stepper.step([]).expect("a step");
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
  let mut stepper: LoopStepper<GameState> = fallen_stepper();
  let bones = |stepper: &LoopStepper<GameState>| stepper.get_state().find_fallen_bones(walker_id()).expect("bones");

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
  let mut stepper: LoopStepper<GameState> = fallen_stepper();
  let bones = |stepper: &LoopStepper<GameState>, id: ObjectId| {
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

  stepper.step([]).expect("a step");
  assert!(Arc::ptr_eq(&lain, &bones(&stepper, walker_id()).expect("bones")));
}

#[test]
fn the_dead_fall_once_and_lie_as_they_fell_offline_and_back() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, fall_state());

  stepper.step([]).expect("a step");
  edit(&mut stepper, |state, _| {
    state
      .world
      .objects
      .set_creature(walker_id(), ObjectCreature { health: 0.0 });
  });
  stepper.step([]).expect("a step");
  assert!(down(&stepper, walker_id()).is_some_and(Knockdown::is_falling));
  step_until(&mut stepper, |stepper| is_lying(stepper, walker_id()));

  let lain: Knockdown = down(&stepper, walker_id()).expect("it lies").clone();
  let bones: Vec<Mat4> = stepper
    .get_state()
    .find_fallen_bones(walker_id())
    .expect("bones")
    .to_vec();

  edit(&mut stepper, |state, _| {
    state.world.objects.take_offline(walker_id());
  });
  stepper.step([]).expect("a step");
  assert_eq!(down(&stepper, walker_id()), Some(&lain));
  assert_eq!(mode(&stepper, walker_id()), None);

  edit(&mut stepper, |state, tick| {
    state.world.objects.bring_online(walker_id(), tick);
  });

  for _ in 0..200 {
    stepper.step([]).expect("a step");
  }

  assert_eq!(down(&stepper, walker_id()), Some(&lain));
  assert_eq!(mode(&stepper, walker_id()), Some(MovementMode::Down));
  assert_eq!(
    &*stepper.get_state().find_fallen_bones(walker_id()).expect("bones"),
    &bones[..]
  );
}

#[test]
fn the_player_falls_with_its_eye_and_a_new_pose_or_flight_stands_it_at_once() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, fall_state());
  let eye = |stepper: &LoopStepper<GameState>| {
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

  stepper.step([]).expect("a step");
  stepper.step([knock_down(player_id())]).expect("a step");
  assert_eq!(mode(&stepper, player_id()), Some(MovementMode::Down));
  step_until(&mut stepper, |stepper| is_lying(stepper, player_id()));
  assert!(eye(&stepper).y < 0.9, "{}", eye(&stepper));
  assert!(eye(&stepper).distance(PLAYER) < 6.0);

  stepper
    .step([GameCommand::World(GameWorldCommand::Noclip)])
    .expect("a step");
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

/// Where each part of a body is and how it moves is all the saved state's, so a game saved and loaded every tick falls,
/// lies and gets up as one that never was.
#[test]
fn falls_and_gets_up_the_same_saved_every_tick() {
  let play = |is_reloaded: bool| {
    let mut stepper: LoopStepper<GameState> = fallen_stepper();

    stepper.step([knock_down(player_id())]).expect("a step");

    (0..400)
      .map(|_| {
        if is_reloaded {
          reload(&mut stepper);
        }

        stepper.step([]).expect("a step");

        GameStateDigest::of(stepper.get_time().tick, stepper.get_state())
      })
      .collect::<Vec<GameStateDigest>>()
  };
  let played: Vec<GameStateDigest> = play(false);

  assert!(played == play(true));
}
