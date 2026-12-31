use xrf_math::glam::{Mat4, Vec3};

use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::object::world_object_key::WorldObjectKey;

/// Place of a host's effect or light.
#[derive(Clone, Debug, PartialEq)]
pub enum WorldHostAnchor {
  /// Socket of an object, such as a weapon's fire point.
  Socket(WorldHostSocket),
  /// Place of an object that is not attached to another, such as a rocket, moved by `offset` in its own space.
  Object { object: WorldObjectKey, offset: Mat4 },
  /// Fixed upright place of the level in renderer space, such as that of an explosion.
  Position(Vec3),
}
