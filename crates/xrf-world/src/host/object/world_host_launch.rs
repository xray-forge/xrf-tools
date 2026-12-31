use crate::host::object::world_host_socket::WorldHostSocket;
use crate::host::object::world_object_key::WorldObjectKey;

/// Movable object drawn as leaving a socket, though the host has it start elsewhere, as a rocket flies from the eye that
/// aims it and is seen to leave the muzzle.
///
/// The way from the object to the socket is measured on the first frame that lists it. A missing socket shifts nothing.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostLaunch {
  pub object: WorldObjectKey,
  pub from: WorldHostSocket,
  /// Share of that way the object is drawn off its place this frame: 1 at the socket, 0 at its place.
  pub share: f32,
}
