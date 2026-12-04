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
  /// Passable material the capsule is in, such as water or bushes, which X-Ray takes for the character's own in place
  /// of the ground's (`foot_material_update`); the deepest in, `None` outside any.
  pub passable_material: Option<u16>,
}

impl CharacterControllerState {
  /// Returns the material the character counts as on, X-Ray's last material: the passable one it stands in, else the
  /// ground's; `None` in the air outside any passable one.
  pub fn get_contact_material(&self) -> Option<u16> {
    self.passable_material.or(self.ground_material)
  }
}
