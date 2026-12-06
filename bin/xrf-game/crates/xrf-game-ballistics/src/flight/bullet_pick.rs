use xrf_math::glam::Vec3;

use crate::config::ballistics_config::BallisticsConfig;
use crate::flight::bullet::Bullet;
use crate::flight::bullet_trajectory::BulletTrajectory;

impl Bullet {
  /// Metres the arc between two picked times may stray from the straight line traced between them.
  const PICK_ERROR: f32 = 0.1;

  /// Halvings a pick stops at: an `f32` range closes to X-Ray's epsilon well before, so this only bounds a range a
  /// broken config fills with no number.
  const MAX_HALVINGS: u32 = 64;

  /// `trajectory_select_pick_time`: the furthest time from `low` toward `high` the bullet may trace in one straight
  /// line, short of its range left and of straying further than [`Self::PICK_ERROR`] from its arc.
  pub(crate) fn pick_time(&self, config: &BallisticsConfig, (low, high): (f32, f32)) -> f32 {
    let (picked, is_final): (f32, bool) = self.pick_ranges(config, (low, high));

    if is_final {
      return picked.min(high);
    }

    let (mut near, mut far, mut check): (f32, f32, f32) = (low, picked, picked);

    for _ in 0..Self::MAX_HALVINGS {
      if BulletTrajectory::is_similar(near, far) {
        break;
      }

      if self.trajectory.get_pick_error(config, (low, check)) < Self::PICK_ERROR {
        near = check;
      } else {
        far = check;
      }

      check = near.midpoint(far);
    }

    near
  }

  /// `trajectory_select_pick_ranges`: the furthest time within the range left, in the part of the arc `low` starts
  /// in, and whether that time stands as picked, which it does where the bullet only falls from `low`.
  fn pick_ranges(&self, config: &BallisticsConfig, (low, high): (f32, f32)) -> (f32, bool) {
    let resistance: f32 = config.air_resistance;

    if resistance * (low + BulletTrajectory::FALL_EPSILON) >= 1.0 {
      return (self.pick_falling(config, (low, high)), true);
    }

    if resistance * (high + BulletTrajectory::FALL_EPSILON) < 1.0 {
      return (self.pick_parabolic(config, (low, high)), false);
    }

    let fall_time: f32 = (1.0 / resistance - BulletTrajectory::FALL_EPSILON).max(0.0);

    if BulletTrajectory::is_similar(fall_time, low) {
      (self.pick_falling(config, (fall_time, high)), false)
    } else {
      (self.pick_parabolic(config, (low, fall_time)), false)
    }
  }

  /// `trajectory_select_pick_gravity`: `high` if falling from `low` takes the bullet no further than its range left,
  /// else when falling at its speed would reach it.
  fn pick_falling(&self, config: &BallisticsConfig, (low, high): (f32, f32)) -> f32 {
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

    BulletTrajectory::clamp(low + time, (low, high))
  }

  /// `trajectory_select_pick_parabolic`: the furthest time toward `high` at which the arc from `low`, measured through
  /// its middle, is still shorter than the range left.
  fn pick_parabolic(&self, config: &BallisticsConfig, (low, high): (f32, f32)) -> f32 {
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
