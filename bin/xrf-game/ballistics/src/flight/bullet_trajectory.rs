use xrf_game_objects::{StateDigest, StateHasher};
use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;

/// The arc a bullet flies from where it last started, as `Level_Bullet_Manager.cpp` gives it: air resistance takes
/// its start velocity down linearly until, a tenth of a second short of it running out, the bullet only falls on with
/// what it has left. Times are seconds since the start; a bullet fired straight up or down falls by gravity alone.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BulletTrajectory {
  pub start_position: Vec3,
  /// Metres a second.
  pub start_velocity: Vec3,
}

impl BulletTrajectory {
  /// Seconds short of air resistance stopping the bullet at which it only falls (`air_resistance_epsilon`).
  pub const FALL_EPSILON: f32 = 0.1;

  /// `trajectory_velocity`: the velocity `time` seconds in.
  pub fn get_velocity(&self, config: &BallisticsConfig, time: f32) -> Vec3 {
    // Twice the position's parabolic time, as monolith's `trajectory_velocity` has it against its
    // `trajectory_position`: kept so bullets fly as there.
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

  /// `trajectory_position`: the position `time` seconds in.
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

  /// `trajectory_pick_error`: how far the arc between `low` and `high` strays at its middle from the straight line
  /// between them.
  pub fn get_pick_error(&self, config: &BallisticsConfig, (low, high): (f32, f32)) -> f32 {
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

  /// Whether the bullet started with no velocity across the ground, as `fis_zero` takes its square.
  pub(crate) fn is_vertical(&self) -> bool {
    Self::is_zero(Self::get_across(self.start_velocity).length_squared())
  }

  /// `vector` along the ground alone.
  pub(crate) fn get_across(vector: Vec3) -> Vec3 {
    Vec3::new(vector.x, 0.0, vector.z)
  }

  /// `fis_zero`: whether `value` is within X-Ray's smallest epsilon of zero.
  pub(crate) fn is_zero(value: f32) -> bool {
    value.abs() < 1e-7
  }

  /// `fsimilar`: whether `a` and `b` are within X-Ray's epsilon of each other.
  pub(crate) fn is_similar(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
  }

  /// X-Ray's `clamp`: below `low` gives `low`, else above `high` gives `high`, so a range the wrong way round gives
  /// `low`.
  pub(crate) fn clamp(value: f32, (low, high): (f32, f32)) -> f32 {
    if value < low {
      low
    } else if value > high {
      high
    } else {
      value
    }
  }

  /// `parabolic_velocity`.
  fn get_parabolic_velocity(&self, config: &BallisticsConfig, time: f32) -> Vec3 {
    self.start_velocity * (1.0 - config.air_resistance * time).max(0.0) + config.get_gravity() * time
  }

  /// `parabolic_position`.
  fn get_parabolic_position(&self, config: &BallisticsConfig, time: f32) -> Vec3 {
    let half_square: f32 = time * time * 0.5;

    self.start_position + self.start_velocity * time - self.start_velocity * (config.air_resistance * half_square)
      + config.get_gravity() * half_square
  }
}

impl StateDigest for BulletTrajectory {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self {
      start_position,
      start_velocity,
    } = self;

    start_position.digest(hasher);
    start_velocity.digest(hasher);
  }
}
