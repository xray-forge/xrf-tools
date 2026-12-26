use xrf_math::glam::Mat4;

use crate::host::object::world_object_key::WorldObjectKey;

/// Transform of a movable hosted object this frame, sent without a new object revision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostTransform {
  pub key: WorldObjectKey,
  /// `XFORM` in renderer space.
  pub transform: Mat4,
  /// Whether the object teleported instead of moving, so it draws no motion from its previous place.
  pub is_teleport: bool,
}
