use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};
use std::ops::RangeInclusive;

use serde::Serialize;
use xrf_game_contract::MovementHeading;
use xrf_game_definition::Definition;
use xrf_math::glam::{EulerRot, Quat, Vec3};

/// Where a strike finds its target: how far, and at which angles off where the monster faces. xray16: `SAAParam::foh`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct AttackReach {
  /// The farthest it reaches, from its feet to its target's.
  #[field(min = 0, unit = "metres")]
  pub distance: f32,
  /// The least angle to its left, below zero to its right; without it, a quarter turn to its right.
  #[field(unit = "radians")]
  pub min_yaw: Option<f32>,
  /// The most angle to its left; without it, a quarter turn.
  #[field(unit = "radians")]
  pub max_yaw: Option<f32>,
  /// The least angle up, below zero down; without it, straight down.
  #[field(unit = "radians")]
  pub min_pitch: Option<f32>,
  /// The most angle up; without it, straight up.
  #[field(unit = "radians")]
  pub max_pitch: Option<f32>,
}

impl AttackReach {
  /// Creates the reach of a leaping body: `distance`, and a sixth of a half turn to every side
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

  /// Returns the angles to the side it reaches, left positive.
  pub(crate) fn get_yaw(&self) -> RangeInclusive<f32> {
    self.min_yaw.unwrap_or(-FRAC_PI_2)..=self.max_yaw.unwrap_or(FRAC_PI_2)
  }

  /// Returns the angles up it reaches.
  pub(crate) fn get_pitch(&self) -> RangeInclusive<f32> {
    self.min_pitch.unwrap_or(-FRAC_PI_2)..=self.max_pitch.unwrap_or(FRAC_PI_2)
  }

  /// Whether an attacker facing `heading` reaches a target `offset` metres from it.
  pub(crate) fn covers(&self, heading: MovementHeading, offset: Vec3) -> bool {
    let local: Vec3 = Quat::from_euler(EulerRot::YXZ, -heading.yaw, 0.0, 0.0) * offset;
    let angles: MovementHeading = MovementHeading::of(local);

    offset.length() <= self.distance
      && self.get_yaw().contains(&-angles.yaw)
      && self.get_pitch().contains(&-angles.pitch)
  }
}
