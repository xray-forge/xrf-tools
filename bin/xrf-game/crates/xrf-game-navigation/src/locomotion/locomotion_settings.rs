use serde::Serialize;
use xrf_math::glam::Vec3;

use crate::locomotion::creature_locomotion_definition::CreatureLocomotionDefinition;

/// Speeds and width of a creature (Unreal `MaxWalkSpeed`, `MaxAcceleration`, `RotationRate`, `AgentRadius`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct LocomotionSettings {
  /// Forward walking speed in m/s.
  pub max_walk_speed: f32,
  /// Forward running speed in m/s.
  pub max_run_speed: f32,
  /// Rate of speeding up and slowing down in m/s².
  pub acceleration: f32,
  /// Turning speed in radians per second.
  pub rotation_rate: f32,
  /// Distance from the middle to the side in metres.
  pub radius: f32,
}

impl LocomotionSettings {
  /// Radius in metres of a creature without a body.
  pub const DEFAULT_RADIUS: f32 = 0.35;

  /// Cosine of the sharpest bend taken at full speed, 67.5° (X-Ray's `BAD_PATH_ANGLE`).
  const SHARP_BEND_COS: f32 = 0.382_683_43;

  /// Creates the settings of a creature that moves by `definition` in a body of `radius`, [`Self::DEFAULT_RADIUS`]
  /// without one.
  pub fn new(definition: &CreatureLocomotionDefinition, radius: Option<f32>) -> Self {
    Self {
      max_walk_speed: definition.walk_speed,
      max_run_speed: definition.run_speed.unwrap_or(definition.walk_speed),
      acceleration: definition.acceleration,
      rotation_rate: definition.turn_rate,
      radius: radius.unwrap_or(Self::DEFAULT_RADIUS),
    }
  }

  /// Returns whether a creature at `speed` m/s runs, which is nearer its run than its walk.
  pub fn is_running(&self, speed: f32) -> bool {
    speed > f32::midpoint(self.max_walk_speed, self.max_run_speed)
  }

  /// Returns the speed after `seconds` of a creature moving at `velocity` that turns to go along `way` at `speed`.
  ///
  /// It speeds up and slows down at its acceleration, and takes a sharp bend at a walk.
  pub(crate) fn accelerate(&self, velocity: Vec3, way: Vec3, speed: f32, seconds: f32) -> f32 {
    let travel: Vec3 = velocity.with_y(0.0);
    let start: f32 = if Self::is_sharp_bend(travel, way) {
      travel.length().min(self.max_walk_speed)
    } else {
      travel.length()
    };
    let change: f32 = self.acceleration * seconds;

    speed.max(start - change).min(start + change)
  }

  /// Returns whether going on along `after` from `before` turns by more than the angle of [`Self::SHARP_BEND_COS`].
  pub(crate) fn is_sharp_bend(before: Vec3, after: Vec3) -> bool {
    before.dot(after) < Self::SHARP_BEND_COS * before.length() * after.length()
  }
}
