use std::sync::Arc;

use xrf_math::glam::Mat4;

use crate::host::object::world_object_key::WorldObjectKey;

/// Where a host stands every bone of one of its animated objects for a frame, in place of the cycles it plays, as a
/// body falling limp is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostPose {
  pub key: WorldObjectKey,
  /// Each bone's transform in the object's space, by bone index of its visual's skeleton. The same `Arc` as the frame
  /// before says that nothing moved, which costs a frame nothing.
  pub bones: Arc<[Mat4]>,
}
