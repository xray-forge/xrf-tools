use xrf_math::glam::{Mat4, Vec4};

use crate::host::object::world_object_key::WorldObjectKey;

/// One object whose lighting is asked of the workers: where it stands, and its model's sphere in the model's own space.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EstimateAsk {
  pub key: WorldObjectKey,
  /// Its `XFORM`, in renderer space.
  pub transform: Mat4,
  /// Its model's bounding sphere, centre and radius, in renderer space.
  pub sphere: Vec4,
}
