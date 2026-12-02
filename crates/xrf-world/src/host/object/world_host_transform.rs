use xrf_math::glam::Mat4;

use crate::host::object::world_object_key::WorldObjectKey;

/// Movable hosted object transform for this frame, between object read revisions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldHostTransform {
  pub key: WorldObjectKey,
  /// `XFORM` in renderer space.
  pub transform: Mat4,
  /// Whether the object teleported rather than moved, so it draws no motion from its previous position.
  pub is_teleport: bool,
}
