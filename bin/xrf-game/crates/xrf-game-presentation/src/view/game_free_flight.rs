use std::time::Instant;

use xrf_game_contract::{MovementHeading, MovementInputKind, MovementInputState};
use xrf_game_movement::{FlyMode, MovementCamera};
use xrf_math::glam::Vec3;

/// Flight of the free camera: its pose, held input and speed at the last change.
///
/// Between changes it flies straight by the `noclip` rule (`FlyMode`), so the render thread computes the pose of any
/// moment without writing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameFreeFlight {
  position: Vec3,
  heading: MovementHeading,
  held: MovementInputState,
  mode: FlyMode,
  /// Time of the last change.
  since: Instant,
}

impl GameFreeFlight {
  /// Lowest speed, in metres per second.
  pub(crate) const SLOWEST: f32 = 0.5;

  /// Highest speed, in metres per second.
  pub(crate) const FASTEST: f32 = 160.0;

  /// Most wheel notches counted at once; the whole speed range is under nine doublings.
  const MOST_NOTCHES: f32 = 16.0;

  /// Creates a flight from `camera` at `now`, with no input held, at the `noclip` speed.
  pub fn new(camera: MovementCamera, now: Instant) -> Self {
    Self {
      position: camera.position,
      heading: camera.get_heading(),
      held: MovementInputState::default(),
      mode: FlyMode::default(),
      since: now,
    }
  }

  /// Returns the camera at `now`; a time before the last change returns the pose at that change.
  pub fn get_camera(&self, now: Instant) -> MovementCamera {
    let mut camera: MovementCamera = MovementCamera::facing(self.position, self.heading);

    self
      .mode
      .step(&mut camera, &self.held, now.saturating_duration_since(self.since));

    camera
  }

  /// Returns the speed in metres per second, without the boost of `accel`.
  pub fn get_speed(&self) -> f32 {
    self.mode.speed
  }

  #[cfg(test)]
  pub(crate) fn get_held(&self) -> &MovementInputState {
    &self.held
  }

  /// Turns the camera at `now` by mouse counts at `sensitivity` radians per count.
  pub(crate) fn turn(&mut self, dx: f32, dy: f32, sensitivity: f32, now: Instant) {
    self.settle(now);
    self.heading = self.heading.turned(dx * sensitivity, dy * sensitivity);
  }

  /// Applies a movement key's press or release, or a release of all keys, at `now`.
  pub(crate) fn press(&mut self, kind: MovementInputKind, now: Instant) {
    self.settle(now);
    self.held.apply(kind);
  }

  /// Doubles the speed per wheel notch up and halves it per notch down, from `now`.
  ///
  /// The speed is clamped from [`Self::SLOWEST`] to [`Self::FASTEST`]; `notches` that are not a number change nothing.
  pub(crate) fn scale_speed(&mut self, notches: f32, now: Instant) {
    if !notches.is_finite() {
      return;
    }

    self.settle(now);
    self.mode.speed = (self.mode.speed * notches.clamp(-Self::MOST_NOTCHES, Self::MOST_NOTCHES).exp2())
      .clamp(Self::SLOWEST, Self::FASTEST);
  }

  /// Places the camera at `camera` at `now`, keeping its held input and speed.
  pub(crate) fn stand(&mut self, camera: MovementCamera, now: Instant) {
    self.position = camera.position;
    self.heading = camera.get_heading();
    self.since = now;
  }

  /// Flies on to `now` and makes that the last change.
  fn settle(&mut self, now: Instant) {
    self.position = self.get_camera(now).position;
    self.since = self.since.max(now);
  }
}
