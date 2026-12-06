use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;
use crate::flight::bullet_trajectory::BulletTrajectory;

const TRAJECTORY: BulletTrajectory = BulletTrajectory {
  start_position: Vec3::new(0.0, 1.0, 0.0),
  start_velocity: Vec3::new(100.0, 0.0, 0.0),
};

fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-3), "{actual} is not {expected}");
}

// Half a second in at a resistance of 1, the bullet kept half its start velocity and lost a quarter of its way.
#[test]
fn air_resistance_slows_the_bullet_linearly_under_gravity() {
  let config: BallisticsConfig = BallisticsConfig::default();

  assert_near(TRAJECTORY.get_velocity(&config, 0.5), Vec3::new(50.0, -4.905, 0.0));
  assert_near(
    TRAJECTORY.get_position(&config, 0.5),
    Vec3::new(37.5, 1.0 - 9.81 * 0.125, 0.0),
  );
}

// The position's arc ends a tenth of a second short of the resistance stopping the bullet, at 0.9 s, and the bullet
// falls on with the velocity it has there.
#[test]
fn past_its_arc_the_bullet_only_falls() {
  let config: BallisticsConfig = BallisticsConfig::default();
  let at_end: Vec3 = TRAJECTORY.get_position(&config, 0.9);
  let velocity: Vec3 = Vec3::new(10.0, -9.81 * 0.9, 0.0);

  assert_near(at_end, Vec3::new(100.0 * 0.9 - 100.0 * 0.405, 1.0 - 9.81 * 0.405, 0.0));
  assert_near(
    TRAJECTORY.get_position(&config, 1.4),
    at_end + velocity * 0.5 + Vec3::new(0.0, -9.81 * 0.125, 0.0),
  );
}

#[test]
fn a_bullet_fired_straight_down_falls_by_gravity_alone() {
  let config: BallisticsConfig = BallisticsConfig::default();
  let down: BulletTrajectory = BulletTrajectory {
    start_position: Vec3::new(0.0, 100.0, 0.0),
    start_velocity: Vec3::new(0.0, -50.0, 0.0),
  };

  assert_near(
    down.get_position(&config, 0.5),
    Vec3::new(0.0, 100.0 - 25.0 - 9.81 * 0.125, 0.0),
  );
  assert_near(down.get_velocity(&config, 0.5), Vec3::new(0.0, -50.0 - 4.905, 0.0));
}

// A straight arc strays nowhere; a falling one strays by its sag at the middle.
#[test]
fn the_pick_error_is_the_arcs_sag_from_the_straight_line() {
  let config: BallisticsConfig = BallisticsConfig {
    gravity: 0.0,
    ..BallisticsConfig::default()
  };

  assert!(TRAJECTORY.get_pick_error(&config, (0.0, 0.5)) < 1e-4);
  assert!(TRAJECTORY.get_pick_error(&BallisticsConfig::default(), (0.0, 0.5)) > 0.1);
}
