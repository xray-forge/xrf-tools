use xrf_math::glam::Mat4;

use crate::host::object::world_object_key::WorldObjectKey;

/// Where one movable object a feed stands is this frame, between the revisions its standing objects are read at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldFedTransform {
  pub key: WorldObjectKey,
  /// Its `XFORM`, in renderer space.
  pub transform: Mat4,
  /// Whether it is a teleport, put there rather than carried there: it then draws no motion from where it stood.
  pub is_teleport: bool,
}
