use xrf_math::glam::Vec3;

use crate::character::ground_state::GroundState;

/// Character position and ground after a move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacterControllerState {
  /// Bottom of the capsule.
  pub feet: Vec3,
  pub ground: GroundState,
  /// Game material id (from `gamemtl.xr`) under the feet; `None` in the air or on untagged ground.
  pub ground_material: Option<u16>,
}
