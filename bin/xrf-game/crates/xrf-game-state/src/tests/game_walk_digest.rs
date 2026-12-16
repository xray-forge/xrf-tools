//! Tripwires of a repeatable step: the walk on the physics reaches the same digests and state every time, its systems
//! timed or not, and the digest tells two states apart.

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

/// Replay tripwire on foot: a walk over a floor with physics stepped every tick reaches the same digests and
/// state every time. Non-repeating physics, wall clock reads, hash map order or unseeded randomness break it.
#[test]
fn walks_a_recorded_session_on_the_physics_to_the_same_digests_and_state_every_time() {
  let first: Walked = walk();
  let second: Walked = walk();

  assert_eq!(first.digests.len() as u64, WALK_TICKS / GameStateDigest::INTERVAL);
  assert_eq!(first.digests, second.digests);
  // The world by its text, as the digest reads it: the walking actor's id in the player's mover remembers its physics
  // world, so the ids of two worlds never compare equal though they name the same actor.
  assert_eq!(format!("{:?}", first.world), format!("{:?}", second.world));
  assert!(first.progress == second.progress);

  // The walk went somewhere on its feet, so what repeated is the physics' work, and the state moved between digests.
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

/// Timed tripwire: the walk stepped with clock-read system spans, as the loop thread steps it, reaches the same digests
/// and state as an untimed walk, so timing cannot reach what recordings compare.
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
  // The world by its text, its mover's walking actor naming its own physics world.
  assert_eq!(
    format!("{:?}", stepper.get_state().world),
    format!("{:?}", untimed.world)
  );
  assert!(stepper.get_state().progress == untimed.progress);
  // The walk's movement and physics took time worth reading, so the spans were timed, not skipped.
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

  // The tick aside, the held key alone parts them.
  assert_ne!(
    GameStateDigest::of(0, stepper.get_state()),
    GameStateDigest::of(0, walking_stepper().get_state())
  );
}
