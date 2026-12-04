use std::sync::Arc;

use xrf_math::glam::Vec3;

use crate::host::object::world_object_key::WorldObjectKey;

/// A point fixed to a bone of a hosted object, as a weapon's fire point is to its `fire_bone`: it follows the bone as
/// the object's cycles pose it, and a first-person object's shows through the first-person lens.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostSocket {
  pub object: WorldObjectKey,
  /// Bone by name, as the object's visual names it, matched without case.
  pub bone: Arc<str>,
  /// Where it stands in the bone's space, in renderer space.
  pub offset: Vec3,
}
