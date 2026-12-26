use std::time::Duration;

use serde::Serialize;
use xrf_game_contract::MovementHeading;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

use crate::monster::attack_reach::AttackReach;
use crate::monster::strike_hit::StrikeHit;

/// Leap of a monster at its target, and its strike in the air, as in X-Ray's `CControlJump`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct MonsterJump {
  /// Least time between two leaps.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub delay: f32,
  /// Factor on the speed of the slowest jump that reaches the target.
  #[field(default = 1.0, above = 0)]
  pub speed_factor: f32,
  /// Distance of the nearest target the monster leaps at.
  #[field(default = 0.0, min = 0, unit = "metres")]
  pub min_distance: f32,
  /// Distance of the farthest target the monster leaps at.
  #[field(min = 0, unit = "metres")]
  pub max_distance: f32,
  /// Greatest sideways angle between the monster's facing and its target.
  #[field(min = 0, unit = "radians")]
  pub max_angle: f32,
  /// Greatest height of the target above or below the monster; without it, any height.
  #[field(min = 0, unit = "metres")]
  pub max_height: Option<f32>,
  /// Distance from the target at which the monster strikes as it passes.
  #[field(min = 0, unit = "metres")]
  pub strike_distance: f32,
  /// Hit on the target as the monster passes.
  pub hit: StrikeHit,
}

impl MonsterJump {
  pub(crate) fn get_delay(&self) -> Duration {
    Duration::try_from_secs_f32(self.delay).unwrap_or(Duration::MAX)
  }

  /// Returns the reach of the strike in the air.
  pub(crate) fn get_reach(&self) -> AttackReach {
    AttackReach::of_jump(self.strike_distance)
  }

  /// Returns whether a monster facing `heading` may leap at a target `offset` metres from it
  /// (`CControlJump::can_jump`).
  pub(crate) fn can_reach(&self, heading: MovementHeading, offset: Vec3) -> bool {
    let facing: Vec3 = MovementHeading { pitch: 0.0, ..heading }.get_rotation() * Vec3::Z;

    (self.min_distance..=self.max_distance).contains(&offset.length())
      && self.max_height.is_none_or(|height| offset.y.abs() <= height)
      && facing.angle_between(offset.with_y(0.0)) <= self.max_angle
  }
}
