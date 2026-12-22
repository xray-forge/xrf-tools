use xrf_error::XrfResult;
use xrf_math::glam::Vec3;
use xrf_physics::{CharacterControllerSettings, PhysicsWorld};

/// The path of a jump from one place to another, falling freely (Unreal `SuggestProjectileVelocity_CustomArc`).
/// xray16: `CPHMovementControl::Jump`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct JumpArc {
  from: Vec3,
  /// Velocity in m/s it leaves the ground at.
  pub(crate) velocity: Vec3,
  /// Seconds until it comes down.
  pub(crate) seconds: f32,
}

impl JumpArc {
  /// Most seconds of the jump between two places the body is tried at.
  const CHECK_INTERVAL: f32 = 0.1;

  /// Creates the arc from `from` that comes down on `to`, rising `rise` metres over the higher of the two.
  pub(crate) fn over(from: Vec3, to: Vec3, rise: f32) -> Self {
    let gravity: f32 = -PhysicsWorld::GRAVITY.y;
    let top: f32 = from.y.max(to.y) + rise;
    let up: f32 = (2.0 * gravity * (top - from.y)).sqrt();
    let seconds: f32 = up / gravity + (2.0 * (top - to.y) / gravity).sqrt();

    Self {
      from,
      velocity: ((to - from) / seconds).with_y(up),
      seconds,
    }
  }

  /// Creates the arc from `from` that comes to `to` in `seconds`.
  pub(crate) fn within(from: Vec3, to: Vec3, seconds: f32) -> Self {
    Self {
      from,
      velocity: (to - from) / seconds - PhysicsWorld::GRAVITY * (seconds / 2.0),
      seconds,
    }
  }

  /// Returns the seconds the slowest jump that covers `way` takes (`CPHMovementControl::JumpMinVelTime`).
  pub(crate) fn find_slowest_seconds(way: Vec3) -> f32 {
    (2.0 * way.length() / -PhysicsWorld::GRAVITY.y).sqrt()
  }

  /// Whether `character` meets nothing along the arc until its feet are where `is_arrived` holds, tried at places less
  /// than its width apart.
  ///
  /// # Errors
  ///
  /// Returns an error when a place is out of the physics world's range.
  pub(crate) fn is_clear(
    &self,
    physics: &PhysicsWorld,
    character: &CharacterControllerSettings,
    is_arrived: impl Fn(Vec3, f32) -> bool,
  ) -> XrfResult<bool> {
    let speed: f32 = self.velocity.with_y(0.0).length();
    let interval: f32 = (2.0 * character.radius / speed.max(f32::EPSILON)).min(Self::CHECK_INTERVAL);
    let checks: u32 = (self.seconds / interval) as u32;

    for check in 1..=checks {
      let seconds: f32 = check as f32 * interval;
      let feet: Vec3 = self.find_feet(seconds);

      if is_arrived(feet, seconds) {
        break;
      }

      if !physics.has_room(character, feet)? {
        return Ok(false);
      }
    }

    Ok(true)
  }

  /// Returns where the feet are `seconds` after the jump.
  pub(crate) fn find_feet(&self, seconds: f32) -> Vec3 {
    self.from + (self.velocity + PhysicsWorld::GRAVITY * (seconds / 2.0)) * seconds
  }
}
