use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

use crate::contact::material_contact_kind::MaterialContactKind;

/// An object meeting a material this tick in a way that sounds: a step, a jump or a landing. The game state fills it
/// from the systems that move objects, so this crate depends on none of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaterialContact {
  pub object: ObjectId,
  pub kind: MaterialContactKind,
  /// Game material id in `gamemtl.xr` met; `None` where it has none, which sounds of nothing.
  pub material: Option<u16>,
  /// Feet in engine space.
  pub feet: Vec3,
}
