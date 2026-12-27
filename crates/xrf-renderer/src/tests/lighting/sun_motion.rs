use xrf_math::glam::{Quat, Vec3};

use crate::lighting::sun::sun_motion::SunMotion;
use crate::tests::support::test_time::at;

const HELD_TURN: f32 = 0.01;
const LEAD: f32 = SunMotion::LEAD * HELD_TURN;

/// Returns the sun's direction `angle` radians along its way.
fn get_sun(angle: f32) -> Vec3 {
  let start: Vec3 = Vec3::new(0.3, -1.0, 0.2).normalize();

  Quat::from_axis_angle(start.any_orthonormal_vector(), angle) * start
}

/// Follows twenty frames of the sun turning from `angle`, answering where it ends.
fn turn(motion: &mut SunMotion, angle: f32) -> f32 {
  const STEP: f32 = 1e-5;

  for frame in 0..=20 {
    motion.follow(
      get_sun(angle + frame as f32 * STEP),
      at(f64::from(angle + frame as f32 * STEP)),
    );
  }

  angle + 20.0 * STEP
}

#[test]
fn sun_motion_aims_at_a_sun_that_has_not_turned() {
  let mut motion: SunMotion = SunMotion::default();

  for _ in 0..3 {
    motion.follow(get_sun(0.0), at(0.0));
  }

  assert_eq!(motion.aim(get_sun(0.0), HELD_TURN).light, get_sun(0.0));
}

#[test]
fn sun_motion_leads_a_turning_sun_and_keeps_the_lead_once_it_stops() {
  let mut motion: SunMotion = SunMotion::default();
  let angle: f32 = turn(&mut motion, 0.0);
  let turning: Vec3 = motion.aim(get_sun(angle), HELD_TURN).light;

  assert!(turning.distance(get_sun(angle + LEAD)) < LEAD * 0.1);

  for _ in 0..1000 {
    motion.follow(get_sun(angle), at(1.0));
  }

  assert_eq!(motion.aim(get_sun(angle), HELD_TURN).light, turning);
}

#[test]
fn sun_motion_aims_at_a_sun_that_jumped_until_it_turns_again() {
  let mut motion: SunMotion = SunMotion::default();

  turn(&mut motion, 0.0);
  motion.follow(get_sun(1.0), at(1.0));
  assert_eq!(motion.aim(get_sun(1.0), HELD_TURN).light, get_sun(1.0));

  let angle: f32 = turn(&mut motion, 1.0);

  assert!(
    motion
      .aim(get_sun(angle), HELD_TURN)
      .light
      .distance(get_sun(angle + LEAD))
      < LEAD * 0.1
  );
}
