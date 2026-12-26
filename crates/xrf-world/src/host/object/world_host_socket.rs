use std::sync::Arc;

use xrf_math::glam::Vec3;

use crate::host::object::world_object_key::WorldObjectKey;

/// Point fixed to a bone of a hosted object, as a weapon's fire point is to its `fire_bone`.
///
/// It follows the bone as the object is posed. On a first-person object it is seen through the first-person lens.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostSocket {
  pub object: WorldObjectKey,
  /// Bone name in the object's visual, case-insensitive.
  pub bone: Arc<str>,
  /// Offset from the bone in the bone's space, in renderer space.
  pub offset: Vec3,
}
