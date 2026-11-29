use std::time::Instant;

use xrf_game_movement::{FlyMode, MovementCamera, MovementHeading, MovementInputKind, MovementInputState};
use xrf_math::glam::Vec3;

/// A free camera's flight, presentation's alone: where it stood and faced at its last change, what was held then, how
/// fast it flies, and when that change was. Between changes it flies a straight line by `noclip`'s rule (`FlyMode`), so
/// where it stands at any instant is one step from its last change, which the render thread reads without writing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameFreeFlight {
  position: Vec3,
  heading: MovementHeading,
  held: MovementInputState,
  mode: FlyMode,
  /// When it last changed; it flies on from there.
  since: Instant,
}

impl GameFreeFlight {
  /// The slowest it flies, metres a second.
  pub const SLOWEST: f32 = 0.5;

  /// The fastest it flies, metres a second.
  pub const FASTEST: f32 = 160.0;

  /// The most notches one turn of the wheel counts, either way: the whole range is under nine doublings.
  const MOST_NOTCHES: f32 = 16.0;

  /// A flight standing at `camera` at `now`, holding nothing, at `noclip`'s speed.
  pub fn new(camera: MovementCamera, now: Instant) -> Self {
    Self {
      position: camera.position,
      heading: camera.get_heading(),
      held: MovementInputState::default(),
      mode: FlyMode::default(),
      since: now,
    }
  }

  /// Where it stands and faces at `now`, flown on from its last change; at that change for an instant before it.
  pub fn get_camera(&self, now: Instant) -> MovementCamera {
    let mut camera: MovementCamera = MovementCamera::facing(self.position, self.heading);

    self
      .mode
      .step(&mut camera, &self.held, now.saturating_duration_since(self.since));

    camera
  }

  /// Metres a second it flies at, the accel action's boost aside.
  pub fn get_speed(&self) -> f32 {
    self.mode.speed
  }

  /// What is held.
  pub fn get_held(&self) -> &MovementInputState {
    &self.held
  }

  /// Turns by the mouse's counts at `sensitivity` radians a count at `now`, as the look turns.
  pub(crate) fn turn(&mut self, dx: f32, dy: f32, sensitivity: f32, now: Instant) {
    self.settle(now);
    self.heading = self.heading.turned(dx * sensitivity, dy * sensitivity);
  }

  /// Takes a key bound to movement pressed or let go, or every key let go, at `now`.
  pub(crate) fn press(&mut self, kind: MovementInputKind, now: Instant) {
    self.settle(now);
    self.held.apply(kind);
  }

  /// Doubles its speed for each notch the wheel turned up at `now`, halves it for each down, held from
  /// [`Self::SLOWEST`] to [`Self::FASTEST`]; a turn that is no number changes nothing.
  pub(crate) fn scale_speed(&mut self, notches: f32, now: Instant) {
    if !notches.is_finite() {
      return;
    }

    self.settle(now);
    self.mode.speed = (self.mode.speed * notches.clamp(-Self::MOST_NOTCHES, Self::MOST_NOTCHES).exp2())
      .clamp(Self::SLOWEST, Self::FASTEST);
  }

  /// Stands at `camera` at `now`, holding what it held at the speed it flew.
  #[cfg(feature = "mcp")]
  pub(crate) fn stand(&mut self, camera: MovementCamera, now: Instant) {
    self.position = camera.position;
    self.heading = camera.get_heading();
    self.since = now;
  }

  /// Flies on to `now` and makes that its last change, so what changes next starts from where it stands.
  fn settle(&mut self, now: Instant) {
    self.position = self.get_camera(now).position;
    self.since = self.since.max(now);
  }
}
