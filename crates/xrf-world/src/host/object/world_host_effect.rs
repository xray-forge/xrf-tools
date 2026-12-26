use std::sync::Arc;

use crate::host::object::world_host_socket::WorldHostSocket;

/// Particle effect started once at a socket, such as the flame or smoke of a shot. Its emitter leaves the scene once
/// its particles have died.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostEffect {
  pub socket: WorldHostSocket,
  /// Effect or group in `particles.xr`.
  pub particles: Arc<str>,
  /// Whether the effect follows the socket, as a weapon's flame does (`UpdateFlameParticles`), or stays where it
  /// started, as its smoke does.
  pub is_following: bool,
}
