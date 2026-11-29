use std::f32::consts::FRAC_PI_2;
use std::time::{Duration, Instant};

use xrf_game_movement::{FlyMode, MovementAction, MovementCamera, MovementInputKind};
use xrf_math::glam::Vec3;

use crate::view::game_free_flight::GameFreeFlight;

fn assert_near(actual: Vec3, expected: Vec3) {
  assert!(actual.abs_diff_eq(expected, 1e-3), "{actual} is not {expected}");
}

fn press(action: MovementAction, is_pressed: bool) -> MovementInputKind {
  MovementInputKind::Action { action, is_pressed }
}

#[test]
fn flies_where_it_faces_for_as_long_as_a_key_is_held() {
  let start: Instant = Instant::now();
  let mut flight: GameFreeFlight = GameFreeFlight::new(MovementCamera::default(), start);

  assert_eq!(flight.get_speed(), FlyMode::default().speed, "noclip's speed");

  flight.press(press(MovementAction::Forward, true), start);
  assert_near(
    flight.get_camera(start + Duration::from_millis(500)).position,
    Vec3::new(0.0, 0.0, 5.0),
  );

  flight.press(press(MovementAction::Forward, false), start + Duration::from_secs(2));

  // Two seconds held at 10 m/s, then standing however long after.
  assert_near(
    flight.get_camera(start + Duration::from_secs(9)).position,
    Vec3::new(0.0, 0.0, 20.0),
  );
  // Read for an instant before its last change, it stands at that change.
  assert_near(flight.get_camera(start).position, Vec3::new(0.0, 0.0, 20.0));
}

#[test]
fn keeps_the_distance_flown_when_it_turns_mid_flight() {
  let start: Instant = Instant::now();
  let mut flight: GameFreeFlight = GameFreeFlight::new(MovementCamera::default(), start);

  flight.press(press(MovementAction::Forward, true), start);
  // A quarter turn right after a second: 10 m along `+z`, then along `+x`.
  flight.turn(FRAC_PI_2 / 0.0025, 0.0, 0.0025, start + Duration::from_secs(1));

  let camera: MovementCamera = flight.get_camera(start + Duration::from_secs(2));

  assert_near(camera.position, Vec3::new(10.0, 0.0, 10.0));
  assert_near(camera.get_forward(), Vec3::X);
}

#[test]
fn halves_and_doubles_its_speed_within_its_bounds() {
  let start: Instant = Instant::now();
  let mut flight: GameFreeFlight = GameFreeFlight::new(MovementCamera::default(), start);

  flight.scale_speed(1.0, start);
  assert_eq!(flight.get_speed(), 20.0);
  flight.scale_speed(-2.0, start);
  assert_eq!(flight.get_speed(), 5.0);

  for (notches, speed) in [
    (-100.0, GameFreeFlight::SLOWEST),
    (f32::MAX, GameFreeFlight::FASTEST),
    (f32::NAN, GameFreeFlight::FASTEST),
    (f32::NEG_INFINITY, GameFreeFlight::FASTEST),
    (-1.0e30, GameFreeFlight::SLOWEST),
  ] {
    flight.scale_speed(notches, start);
    assert_eq!(flight.get_speed(), speed, "{notches}");
  }
}

#[cfg(feature = "mcp")]
#[test]
fn keeps_what_is_held_and_its_speed_when_stood_elsewhere() {
  let start: Instant = Instant::now();
  let mut flight: GameFreeFlight = GameFreeFlight::new(MovementCamera::default(), start);

  flight.press(press(MovementAction::Up, true), start);
  flight.scale_speed(1.0, start);
  flight.stand(
    MovementCamera::looking_at(Vec3::new(100.0, 0.0, 0.0), Vec3::new(100.0, 0.0, 1.0)),
    start + Duration::from_secs(1),
  );

  assert_near(
    flight.get_camera(start + Duration::from_secs(2)).position,
    Vec3::new(100.0, 20.0, 0.0),
  );
}
