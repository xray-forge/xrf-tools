use std::time::Duration;

use serde::Serialize;
use xrf_game_contract::MovementHeading;
use xrf_game_definition::Definition;
use xrf_math::glam::Vec3;

use crate::monster::attack_reach::AttackReach;
use crate::monster::strike_hit::StrikeHit;

/// How a monster leaps at its target, and what it strikes with in the air. xray16: `CControlJump`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct MonsterJump {
  /// The least time between two leaps.
  #[field(default = 0.0, min = 0, unit = "seconds")]
  pub delay: f32,
  /// How many times faster it leaps than the slowest jump that gets there.
  #[field(default = 1.0, above = 0)]
  pub speed_factor: f32,
  /// The nearest target it leaps at.
  #[field(default = 0.0, min = 0, unit = "metres")]
  pub min_distance: f32,
  /// The farthest target it leaps at.
  #[field(min = 0, unit = "metres")]
  pub max_distance: f32,
  /// How far to the side of where it faces its target may stand.
  #[field(min = 0, unit = "radians")]
  pub max_angle: f32,
  /// How far over or under it its target may stand; without it, any height.
  #[field(min = 0, unit = "metres")]
  pub max_height: Option<f32>,
  /// How near its target it strikes as it passes.
  #[field(min = 0, unit = "metres")]
  pub strike_distance: f32,
  /// What it does to its target as it passes.
  pub hit: StrikeHit,
}

impl MonsterJump {
  pub(crate) fn get_delay(&self) -> Duration {
    Duration::try_from_secs_f32(self.delay).unwrap_or(Duration::MAX)
  }

  /// Returns where it strikes its target on the way.
  pub(crate) fn get_reach(&self) -> AttackReach {
    AttackReach::of_jump(self.strike_distance)
  }

  /// Whether a monster facing `heading` may leap at a target `offset` metres from it (`CControlJump::can_jump`).
  pub(crate) fn can_reach(&self, heading: MovementHeading, offset: Vec3) -> bool {
    let facing: Vec3 = MovementHeading { pitch: 0.0, ..heading }.get_rotation() * Vec3::Z;

    (self.min_distance..=self.max_distance).contains(&offset.length())
      && self.max_height.is_none_or(|height| offset.y.abs() <= height)
      && facing.angle_between(offset.with_y(0.0)) <= self.max_angle
  }
}
