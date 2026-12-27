use xrf_game_serialization::StateSerialize;
use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;

/// Arc of a bullet from its last start, as in `Level_Bullet_Manager.cpp`. Times are seconds since the start.
///
/// Air resistance lowers the start velocity linearly. [`Self::FALL_EPSILON`] seconds before it reaches zero, the bullet
/// starts to only fall with the velocity it has left. A bullet fired straight up or down falls by gravity alone.
#[derive(Clone, Copy, Debug, Default, PartialEq, StateSerialize)]
pub struct BulletTrajectory {
  pub start_position: Vec3,
  /// Metres a second.
  pub start_velocity: Vec3,
}

impl BulletTrajectory {
  /// Seconds before air resistance would stop the bullet at which it starts to only fall (`air_resistance_epsilon`).
  pub const FALL_EPSILON: f32 = 0.1;

  /// Returns the velocity after `time` seconds (`trajectory_velocity`).
  pub fn get_velocity(&self, config: &BallisticsConfig, time: f32) -> Vec3 {
    // `trajectory_velocity` divides 2 by the resistance where `trajectory_position` divides 1; kept so bullets fly as
    // in X-Ray.
    let parabolic_time: f32 = (2.0 / config.air_resistance - Self::FALL_EPSILON).max(0.0);
    let fall_time: f32 = time - parabolic_time;
    let gravity: Vec3 = config.get_gravity();

    if fall_time < 0.0 {
      return if self.is_vertical() {
        self.start_velocity + gravity * time
      } else {
        self.get_parabolic_velocity(config, time)
      };
    }

    self.get_parabolic_velocity(config, parabolic_time) + gravity * fall_time
  }

  /// Returns the position after `time` seconds (`trajectory_position`).
  pub fn get_position(&self, config: &BallisticsConfig, time: f32) -> Vec3 {
    let parabolic_time: f32 = (1.0 / config.air_resistance - Self::FALL_EPSILON).max(0.0);
    let fall_time: f32 = time - parabolic_time;
    let gravity: Vec3 = config.get_gravity();

    if fall_time < 0.0 {
      return if self.is_vertical() {
        self.start_position + self.start_velocity * time + gravity * (time * time * 0.5)
      } else {
        self.get_parabolic_position(config, time)
      };
    }

    self.get_parabolic_position(config, parabolic_time)
      + self.get_parabolic_velocity(config, parabolic_time) * fall_time
      + gravity * (fall_time * fall_time * 0.5)
  }

  /// Returns the distance in metres between the arc's middle and the straight line from `low` to `high`
  /// (`trajectory_pick_error`).
  pub fn get_pick_error(&self, config: &BallisticsConfig, low: f32, high: f32) -> f32 {
    let start: Vec3 = self.get_position(config, low);
    let target: Vec3 = self.get_position(config, high);
    let middle: Vec3 = self.get_position(config, low.midpoint(high));
    let to_middle: Vec3 = middle - start;
    let magnitude: f32 = to_middle.length();

    if magnitude <= 0.0 {
      return 0.0;
    }

    let cosine: f32 = (to_middle / magnitude)
      .dot((target - start).normalize_or_zero())
      .clamp(-1.0, 1.0);

    magnitude * (1.0 - cosine * cosine).sqrt()
  }

  /// Returns whether the start velocity has no horizontal part, testing its square as `fis_zero` does.
  pub(crate) fn is_vertical(&self) -> bool {
    Self::is_zero(Self::get_across(self.start_velocity).length_squared())
  }

  /// Returns the horizontal part of `vector`.
  pub(crate) fn get_across(vector: Vec3) -> Vec3 {
    Vec3::new(vector.x, 0.0, vector.z)
  }

  /// Returns whether `value` is within X-Ray's smallest epsilon of zero (`fis_zero`).
  pub(crate) fn is_zero(value: f32) -> bool {
    value.abs() < 1e-7
  }

  /// Returns whether `a` and `b` are within X-Ray's epsilon of each other (`fsimilar`).
  pub(crate) fn is_similar(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
  }

  /// Clamps `value` as X-Ray's `clamp` does, checking `low` first, so a reversed range gives `low` for a value under
  /// it.
  pub(crate) fn clamp(value: f32, low: f32, high: f32) -> f32 {
    if value < low {
      low
    } else if value > high {
      high
    } else {
      value
    }
  }

  /// Returns the velocity while air resistance acts (`parabolic_velocity`).
  fn get_parabolic_velocity(&self, config: &BallisticsConfig, time: f32) -> Vec3 {
    self.start_velocity * (1.0 - config.air_resistance * time).max(0.0) + config.get_gravity() * time
  }

  /// Returns the position while air resistance acts (`parabolic_position`).
  fn get_parabolic_position(&self, config: &BallisticsConfig, time: f32) -> Vec3 {
    let half_square: f32 = time * time * 0.5;

    self.start_position + self.start_velocity * time - self.start_velocity * (config.air_resistance * half_square)
      + config.get_gravity() * half_square
  }
}
