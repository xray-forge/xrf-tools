use std::sync::Arc;

use xrf_math::glam::Mat4;

use crate::host::object::world_object_key::WorldObjectKey;

/// Bone transforms a host sets on an animated object for a frame in place of its cycles, as for a ragdoll.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostPose {
  pub key: WorldObjectKey,
  /// Transform of each bone in the object's space, by bone index of the visual's skeleton. Passing the previous frame's
  /// `Arc` means nothing moved and costs nothing.
  pub bones: Arc<[Mat4]>,
}
