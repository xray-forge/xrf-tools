use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// Holder a creature may search now by the inventory's rule, with its position in engine space. The use key finds a
/// holder without bone shapes by that position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameSearchableHolder {
  pub(crate) holder: ObjectId,
  pub(crate) position: Vec3,
}
