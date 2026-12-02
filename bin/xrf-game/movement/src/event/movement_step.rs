use xrf_math::glam::Vec3;

use crate::mode::walk_pace::WalkPace;

/// Footstep of the walking player, one stride along the ground: position, ground material and pace, which select its
/// sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MovementStep {
  /// Feet in engine space.
  pub feet: Vec3,
  /// Ground game material id in `gamemtl.xr`.
  pub ground_material: u16,
  pub pace: WalkPace,
}
