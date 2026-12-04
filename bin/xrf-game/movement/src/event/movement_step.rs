use xrf_math::glam::Vec3;

use crate::mode::walk_pace::WalkPace;

/// Footstep of the walking player, one stride along the ground: position, material and pace, which select its sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementStep {
  /// Feet in engine space.
  pub feet: Vec3,
  /// Game material id in `gamemtl.xr` the step sounds on: the passable one the body stands in, such as water, else the
  /// ground's (X-Ray's last material).
  pub material: u16,
  pub pace: WalkPace,
}
