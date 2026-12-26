use xrf_math::glam::Vec3;

use crate::character::ground_state::GroundState;

/// Character position and ground after a move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CharacterControllerState {
  /// Position of the capsule's bottom.
  pub feet: Vec3,
  pub ground: GroundState,
  /// Game material id (from `gamemtl.xr`) under the feet; `None` in the air or on untagged ground.
  pub ground_material: Option<u16>,
  /// Passable material the capsule is deepest in, such as water or bushes; `None` outside any. X-Ray takes it for the
  /// character's own material in place of the ground's (`foot_material_update`).
  pub passable_material: Option<u16>,
}

impl CharacterControllerState {
  /// Returns the material the character counts as on, X-Ray's last material: the passable one it stands in, otherwise
  /// the ground's. It is `None` in the air outside any passable material.
  pub fn get_contact_material(&self) -> Option<u16> {
    self.passable_material.or(self.ground_material)
  }
}
