use xrf_math::glam::{Mat4, Vec4};

use crate::host::object::world_object_key::WorldObjectKey;

/// Lighting request for one object: its transform and model sphere.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EstimateRequest {
  /// Its number among the scene's requests, which its answer carries back.
  pub number: u32,
  pub key: WorldObjectKey,
  /// `XFORM` in renderer space.
  pub transform: Mat4,
  /// Model bounding sphere, centre and radius, in renderer space.
  pub sphere: Vec4,
}
