use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;
use crate::flight::bullet::Bullet;
use crate::flight::bullet_trajectory::BulletTrajectory;

impl Bullet {
  /// Most metres the arc between two picked times may stray from the straight line traced between them.
  const PICK_ERROR: f32 = 0.1;

  /// Most halvings of one pick. An `f32` range reaches X-Ray's epsilon well before, so this only bounds a range that a
  /// broken config fills with NaN.
  const MAX_HALVINGS: u32 = 64;

  /// Returns the latest time from `low` toward `high` that one straight line may be traced to
  /// (`trajectory_select_pick_time`).
  ///
  /// The line ends within the range left and strays at most [`Self::PICK_ERROR`] from the arc.
  pub(crate) fn pick_time(&self, config: &BallisticsConfig, low: f32, high: f32) -> f32 {
    let (picked, is_final): (f32, bool) = self.pick_ranges(config, low, high);

    if is_final {
      return picked.min(high);
    }

    let (mut near, mut far, mut check): (f32, f32, f32) = (low, picked, picked);

    for _ in 0..Self::MAX_HALVINGS {
      if BulletTrajectory::is_similar(near, far) {
        break;
      }

      if self.trajectory.get_pick_error(config, low, check) < Self::PICK_ERROR {
        near = check;
      } else {
        far = check;
      }

      check = near.midpoint(far);
    }

    near
  }

  /// Returns the latest time within the range left, on the part of the arc `low` lies in, and whether that time is
  /// final (`trajectory_select_pick_ranges`).
  ///
  /// The time is final when the bullet only falls from `low` on.
  fn pick_ranges(&self, config: &BallisticsConfig, low: f32, high: f32) -> (f32, bool) {
    let resistance: f32 = config.air_resistance;

    if resistance * (low + BulletTrajectory::FALL_EPSILON) >= 1.0 {
      return (self.pick_falling(config, low, high), true);
    }

    if resistance * (high + BulletTrajectory::FALL_EPSILON) < 1.0 {
      return (self.pick_parabolic(config, low, high), false);
    }

    let fall_time: f32 = (1.0 / resistance - BulletTrajectory::FALL_EPSILON).max(0.0);

    if BulletTrajectory::is_similar(fall_time, low) {
      (self.pick_falling(config, fall_time, high), false)
    } else {
      (self.pick_parabolic(config, low, fall_time), false)
    }
  }

  /// Returns `high` when the fall from `low` stays within the range left, else the time at which falling uses it up
  /// (`trajectory_select_pick_gravity`).
  fn pick_falling(&self, config: &BallisticsConfig, low: f32, high: f32) -> f32 {
    let left: f32 = self.max_distance - self.distance;
    let span: f32 = high - low;
    let flight: f32 = (self.trajectory.start_velocity * span + config.get_gravity() * (span * span * 0.5)).length();

    if flight <= left {
      return high;
    }

    // Without gravity the fall is a straight line at the bullet's speed, the formula's limit.
    let time: f32 = if config.gravity > 0.0 {
      ((self.speed * self.speed + 2.0 * left * config.gravity).sqrt() - self.speed) / config.gravity
    } else {
      left / self.speed
    };

    BulletTrajectory::clamp(low + time, low, high)
  }

  /// Returns the latest time toward `high` at which the arc from `low`, measured through its middle, is shorter than
  /// the range left (`trajectory_select_pick_parabolic`).
  fn pick_parabolic(&self, config: &BallisticsConfig, low: f32, high: f32) -> f32 {
    let left: f32 = self.max_distance - self.distance;
    let start: Vec3 = self.trajectory.get_position(config, low);
    let (mut near, mut far, mut check): (f32, f32, f32) = (low, high, high);

    for _ in 0..Self::MAX_HALVINGS {
      if BulletTrajectory::is_similar(near, far) {
        break;
      }

      let middle: Vec3 = self.trajectory.get_position(config, low + (check - low) * 0.5);
      let target: Vec3 = self.trajectory.get_position(config, check);

      if start.distance(middle) + middle.distance(target) < left {
        near = check;
      } else {
        far = check;
      }

      check = near.midpoint(far);
    }

    near
  }
}
