use xrf_game_objects::ObjectId;
use xrf_math::glam::Vec3;

/// A holder a creature may search now, as the inventory's search rule admits it, and where it stands in engine space,
/// which the use pick meets a holder without bone shapes by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameSearchableHolder {
  pub(crate) holder: ObjectId,
  pub(crate) position: Vec3,
}
