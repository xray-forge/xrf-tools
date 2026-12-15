use std::time::Instant;

use xrf_game_contract::{MovementHeading, MovementInputKind, MovementInputState};
use xrf_game_movement::{FlyMode, MovementCamera};
use xrf_math::glam::Vec3;

/// Free camera flight owned by presentation: pose, held input and speed at the last change, and when it was. Between
/// changes it flies straight by the `noclip` rule (`FlyMode`), so the render thread computes any instant from the last
/// change without writing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameFreeFlight {
  position: Vec3,
  heading: MovementHeading,
  held: MovementInputState,
  mode: FlyMode,
  /// Instant of the last change, from which it flies on.
  since: Instant,
}

impl GameFreeFlight {
  /// Minimum speed in metres per second.
  pub(crate) const SLOWEST: f32 = 0.5;

  /// Maximum speed in metres per second.
  pub(crate) const FASTEST: f32 = 160.0;

  /// Maximum notches counted per wheel turn in either direction; the whole range is under nine doublings.
  const MOST_NOTCHES: f32 = 16.0;

  /// Creates a flight at `camera` at `now`, holding nothing, at the `noclip` speed.
  pub fn new(camera: MovementCamera, now: Instant) -> Self {
    Self {
      position: camera.position,
      heading: camera.get_heading(),
      held: MovementInputState::default(),
      mode: FlyMode::default(),
      since: now,
    }
  }

  /// Returns the camera at `now`, flown on from the last change; for an earlier instant, the camera at that change.
  pub fn get_camera(&self, now: Instant) -> MovementCamera {
    let mut camera: MovementCamera = MovementCamera::facing(self.position, self.heading);

    self
      .mode
      .step(&mut camera, &self.held, now.saturating_duration_since(self.since));

    camera
  }

  /// Returns the flight speed in metres per second, without the accel boost.
  pub fn get_speed(&self) -> f32 {
    self.mode.speed
  }

  /// Returns the held input, which only the tests read: play reads the flight by its camera.
  #[cfg(test)]
  pub(crate) fn get_held(&self) -> &MovementInputState {
    &self.held
  }

  /// Turns by the mouse counts at `sensitivity` radians per count at `now`, as the control rotation turns.
  pub(crate) fn turn(&mut self, dx: f32, dy: f32, sensitivity: f32, now: Instant) {
    self.settle(now);
    self.heading = self.heading.turned(dx * sensitivity, dy * sensitivity);
  }

  /// Takes a movement key press or release, or a release of all keys, at `now`.
  pub(crate) fn press(&mut self, kind: MovementInputKind, now: Instant) {
    self.settle(now);
    self.held.apply(kind);
  }

  /// Doubles the speed per wheel notch up at `now` and halves it per notch down, clamped from [`Self::SLOWEST`] to
  /// [`Self::FASTEST`]; a non-number turn changes nothing.
  pub(crate) fn scale_speed(&mut self, notches: f32, now: Instant) {
    if !notches.is_finite() {
      return;
    }

    self.settle(now);
    self.mode.speed = (self.mode.speed * notches.clamp(-Self::MOST_NOTCHES, Self::MOST_NOTCHES).exp2())
      .clamp(Self::SLOWEST, Self::FASTEST);
  }

  /// Places the flight at `camera` at `now`, keeping its held input and speed.
  pub(crate) fn stand(&mut self, camera: MovementCamera, now: Instant) {
    self.position = camera.position;
    self.heading = camera.get_heading();
    self.since = now;
  }

  /// Flies on to `now` and makes that the last change, so the next change starts from there.
  fn settle(&mut self, now: Instant) {
    self.position = self.get_camera(now).position;
    self.since = self.since.max(now);
  }
}
