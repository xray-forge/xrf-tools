//! The walk on the physics repeats exactly, timed or not, and the digest tells two states apart.

use std::time::Duration;

use xrf_game_contract::MovementAction;
use xrf_game_loop::{LoopSpans, LoopState, LoopStepper};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{player_id, press};
use crate::fixtures::fixture_walks::{WALK_TICKS, Walked, commands_at, walk, walking_stepper};
use crate::phase::act_system::ActSystem;
use crate::phase::simulate_system::SimulateSystem;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_state::GameState;
use crate::state::game_system::GameSystem;

/// Breaks on non-repeating physics, wall clock reads, hash map order or unseeded randomness.
#[test]
fn walks_a_recorded_session_on_the_physics_to_the_same_digests_and_state_every_time() {
  let first: Walked = walk();
  let second: Walked = walk();

  assert_eq!(first.digests.len() as u64, WALK_TICKS / GameStateDigest::INTERVAL);
  assert_eq!(first.digests, second.digests);
  // Compared as text, because actor ids of two physics worlds never compare equal.
  assert_eq!(format!("{:?}", first.world), format!("{:?}", second.world));
  assert!(first.progress == second.progress);

  // The player really walked, so the physics repeated, and the state moved between digests.
  let player: Vec3 = first
    .world
    .objects
    .get_records()
    .get(player_id())
    .expect("the player's record")
    .position;

  assert!(player.with_y(0.0).length() > 10.0, "{player}");
  assert!(first.strides > 10, "{} strides", first.strides);
  assert!(first.digests.windows(2).all(|pair| pair[0] != pair[1]));
}

/// Timing reads the clock, which must not reach the state.
#[test]
fn walks_to_the_same_digests_and_state_with_its_spans_timed_as_untimed() {
  let untimed: Walked = walk();
  let mut stepper: LoopStepper<GameState> = walking_stepper();
  let mut times: Vec<Duration> = vec![Duration::ZERO; GameState::SYSTEMS.len()];
  let mut timed: Vec<Duration> = vec![Duration::ZERO; GameState::SYSTEMS.len()];
  let mut digests: Vec<GameStateDigest> = Vec::new();

  for tick in 0..WALK_TICKS {
    stepper
      .step_timed(commands_at(tick), LoopSpans::timed(&mut times))
      .expect("a step");

    for (total, time) in timed.iter_mut().zip(&times) {
      *total += *time;
    }

    if stepper.get_time().tick.is_multiple_of(GameStateDigest::INTERVAL) {
      digests.push(GameStateDigest::of(stepper.get_time().tick, stepper.get_state()));
    }
  }

  assert_eq!(digests, untimed.digests);
  // Compared as text, because the walking actor names its physics world.
  assert_eq!(
    format!("{:?}", stepper.get_state().world),
    format!("{:?}", untimed.world)
  );
  assert!(stepper.get_state().progress == untimed.progress);
  // The spans were really timed.
  let time_of = |system: GameSystem| -> Duration {
    timed[GameState::SYSTEMS
      .iter()
      .position(|listed| *listed == system)
      .expect("a listed system")]
  };

  assert!(
    time_of(GameSystem::Act(ActSystem::Movement)) > Duration::ZERO
      && time_of(GameSystem::Simulate(SimulateSystem::Physics)) > Duration::ZERO,
    "{timed:?}"
  );
}

#[test]
fn tells_two_states_apart_by_one_value() {
  let mut stepper: LoopStepper<GameState> = walking_stepper();
  let before: GameStateDigest = GameStateDigest::of(0, stepper.get_state());

  assert_eq!(before, GameStateDigest::of(0, stepper.get_state()));
  assert_ne!(before, GameStateDigest::of(1, stepper.get_state()));
  assert_eq!(before.to_string().len(), 16);

  stepper.step([press(MovementAction::Forward, true)]).expect("a step");

  // Apart from the tick, only the held key differs.
  assert_ne!(
    GameStateDigest::of(0, stepper.get_state()),
    GameStateDigest::of(0, walking_stepper().get_state())
  );
}
