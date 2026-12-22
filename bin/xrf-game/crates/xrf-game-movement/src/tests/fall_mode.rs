//! Drops a body no controller moves through the physics world until ground holds it.

use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, GroundState, PhysicsWorld};

use crate::fall::fall_mode::FallMode;
use crate::fall::fall_step::FallStep;
use crate::tests::fixture_levels::{floor, steep_rough_ground, steep_wall};

/// Seconds a step takes.
const STEP: f32 = 0.01;

/// Falls from `feet` at `velocity` until ground holds the body, and returns the step that landed it; `None` for one
/// still falling after two seconds.
fn land(physics: &mut PhysicsWorld, feet: Vec3, velocity: Vec3) -> Option<FallStep> {
  let (mut feet, mut velocity): (Vec3, Vec3) = (feet, velocity);

  (0..200).find_map(|_| {
    let step: FallStep =
      FallMode::step(physics, &CharacterControllerSettings::default(), feet, velocity, STEP).expect("a step");

    (feet, velocity) = (step.after.feet, step.velocity);

    step.is_landed.then_some(step)
  })
}

#[test]
fn rises_off_the_floor_and_lands_at_the_speed_it_rose_at() {
  let landed: FallStep = land(&mut floor(), Vec3::ZERO, Vec3::new(2.0, 5.0, 0.0)).expect("landed");

  assert!((landed.impact - 5.0).abs() < 0.3, "{landed:?}");
  // Up and down again takes 0.51 s, at 2 m/s ahead all the way.
  assert!((landed.after.feet.x - 1.02).abs() < 0.05, "{landed:?}");
  assert!(landed.after.feet.y.abs() < 0.05, "{landed:?}");
}

#[test]
fn starts_on_the_levels_face_a_little_over_the_feet() {
  let physics: PhysicsWorld = floor();
  let find_start = |height: f32| FallMode::find_start(&physics, Vec3::new(1.0, height, 1.0)).expect("a start");

  // The map a creature walked may lie under the level's face, whose back lets a body through.
  assert!(find_start(-0.4).abs_diff_eq(Vec3::new(1.0, 0.0, 1.0), 1e-4));
  assert_eq!(find_start(0.3), Vec3::new(1.0, 0.3, 1.0));
  assert_eq!(find_start(-0.6), Vec3::new(1.0, -0.6, 1.0));
}

#[test]
fn falls_on_past_a_steep_side_it_touches_at_the_top_of_its_rise() {
  let mut physics: PhysicsWorld = steep_wall();
  // Against the wall, moving down slower than a tick of gravity asks.
  let slow: Vec3 = PhysicsWorld::GRAVITY * -STEP + Vec3::new(3.0, -0.04, 0.0);
  let step: FallStep = FallMode::step(
    &mut physics,
    &CharacterControllerSettings::default(),
    Vec3::new(0.29, 1.0, 0.0),
    slow,
    STEP,
  )
  .expect("a step");

  assert_eq!(step.after.ground, GroundState::OnSteepGround, "touching it");
  assert!(!step.is_landed);
}

#[test]
fn lands_wedged_between_faces_too_steep_to_stand_on() {
  let origin: Vec3 = Vec3::new(500.0, 20.0, -400.0);
  let mut physics: PhysicsWorld = steep_rough_ground(origin);

  assert!(land(&mut physics, origin + Vec3::new(0.1, 0.5, 0.8), Vec3::ZERO).is_some());
}
