use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::contact::material_contact_kind::MaterialContactKind;

/// Contact of an object with a material that makes a sound this tick: a step, a jump or a landing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialContact {
  pub object: ObjectId,
  pub kind: MaterialContactKind,
  /// Id of the material in `gamemtl.xr`, or `None` for no material and no sound.
  pub material: Option<u16>,
  /// Position of the feet in engine space.
  pub feet: Vec3,
}
