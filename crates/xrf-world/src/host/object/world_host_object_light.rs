use xrf_math::glam::Mat4;

use crate::host::object::world_object_key::WorldObjectKey;
use crate::host::object::world_object_light::WorldObjectLight;

/// Light of one of a host's objects, such as a lamp's (`CHangingLamp`). The object need not be drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostObjectLight {
  pub key: WorldObjectKey,
  pub light: WorldObjectLight,
  /// `XFORM` of the object in renderer space.
  pub transform: Mat4,
}
