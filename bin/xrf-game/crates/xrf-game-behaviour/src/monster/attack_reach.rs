use std::f32::consts::{FRAC_PI_2, FRAC_PI_6};
use std::ops::RangeInclusive;

use serde::Serialize;
use xrf_game_contract::MovementHeading;
use xrf_math::glam::{EulerRot, Quat, Vec3};

/// Where an attack finds its target (`SAAParam::foh`): how far, and at which angles off where the attacker faces.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub(crate) struct AttackReach {
  /// Metres between the two's feet.
  pub(crate) distance: f32,
  /// Radians to the side, left positive as X-Ray counts them.
  pub(crate) yaw: RangeInclusive<f32>,
  /// Radians up.
  pub(crate) pitch: RangeInclusive<f32>,
}

impl AttackReach {
  /// Creates the reach of a leaping body: `distance`, and a sixth of a half turn to every side
  /// (`CControlJump::hit_test`).
  pub(crate) fn of_jump(distance: f32) -> Self {
    Self {
      distance,
      yaw: -FRAC_PI_6..=FRAC_PI_6,
      pitch: -FRAC_PI_6..=FRAC_PI_6,
    }
  }

  /// Creates the range of angles from `from` to `to`, neither past a quarter turn.
  pub(crate) fn create_angles(from: f32, to: f32) -> RangeInclusive<f32> {
    from.clamp(-FRAC_PI_2, FRAC_PI_2)..=to.clamp(-FRAC_PI_2, FRAC_PI_2)
  }

  /// Whether an attacker facing `heading` reaches a target `offset` metres from it.
  pub(crate) fn covers(&self, heading: MovementHeading, offset: Vec3) -> bool {
    let local: Vec3 = Quat::from_euler(EulerRot::YXZ, -heading.yaw, 0.0, 0.0) * offset;
    let angles: MovementHeading = MovementHeading::of(local);

    offset.length() <= self.distance && self.yaw.contains(&-angles.yaw) && self.pitch.contains(&-angles.pitch)
  }
}
