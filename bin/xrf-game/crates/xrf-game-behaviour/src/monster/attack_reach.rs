use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};
use std::ops::RangeInclusive;

use serde::Serialize;
use xrf_game_contract::MovementHeading;
use xrf_game_definition::Definition;
use xrf_math::glam::{EulerRot, Quat, Vec3};

/// Space where a strike hits its target, by distance and by the angles from the monster's facing, as in X-Ray's
/// `SAAParam::foh`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct AttackReach {
  /// Greatest distance from the monster's feet to the target's feet.
  #[field(min = 0, unit = "metres")]
  pub distance: f32,
  /// Smallest sideways angle, positive to the left and negative to the right; without it, a quarter turn to the right.
  #[field(unit = "radians")]
  pub min_yaw: Option<f32>,
  /// Largest sideways angle, positive to the left and negative to the right; without it, a quarter turn to the left.
  #[field(unit = "radians")]
  pub max_yaw: Option<f32>,
  /// Smallest vertical angle, positive up and negative down; without it, straight down.
  #[field(unit = "radians")]
  pub min_pitch: Option<f32>,
  /// Largest vertical angle, positive up and negative down; without it, straight up.
  #[field(unit = "radians")]
  pub max_pitch: Option<f32>,
}

impl AttackReach {
  /// Creates the reach of a leaping body: up to `distance`, and 30 degrees to each side, up and down
  /// (`CControlJump::hit_test`).
  pub(crate) fn of_jump(distance: f32) -> Self {
    Self {
      distance,
      min_yaw: Some(-FRAC_PI_6),
      max_yaw: Some(FRAC_PI_6),
      min_pitch: Some(-FRAC_PI_6),
      max_pitch: Some(FRAC_PI_6),
    }
  }

  /// Returns the range of sideways angles, left positive.
  pub(crate) fn get_yaw(&self) -> RangeInclusive<f32> {
    self.min_yaw.unwrap_or(-FRAC_PI_2)..=self.max_yaw.unwrap_or(FRAC_PI_2)
  }

  /// Returns the range of vertical angles, up positive.
  pub(crate) fn get_pitch(&self) -> RangeInclusive<f32> {
    self.min_pitch.unwrap_or(-FRAC_PI_2)..=self.max_pitch.unwrap_or(FRAC_PI_2)
  }

  /// Returns whether an attacker facing `heading` reaches a target `offset` metres from it.
  pub(crate) fn covers(&self, heading: MovementHeading, offset: Vec3) -> bool {
    let local: Vec3 = Quat::from_euler(EulerRot::YXZ, -heading.yaw, 0.0, 0.0) * offset;
    let angles: MovementHeading = MovementHeading::of(local);

    offset.length() <= self.distance
      && self.get_yaw().contains(&-angles.yaw)
      && self.get_pitch().contains(&-angles.pitch)
  }
}
