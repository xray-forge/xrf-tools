use xrf_math::glam::Vec3;

use crate::host::object::world_host_socket::WorldHostSocket;

/// Place of a host's effect or light.
#[derive(Clone, Debug, PartialEq)]
pub enum WorldHostAnchor {
  /// Socket of an object, such as a weapon's fire point.
  Socket(WorldHostSocket),
  /// Fixed upright place of the level in renderer space, such as that of an explosion.
  Position(Vec3),
}
