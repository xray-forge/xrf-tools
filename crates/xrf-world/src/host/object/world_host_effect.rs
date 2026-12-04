use std::sync::Arc;

use crate::host::object::world_host_socket::WorldHostSocket;

/// A particle effect started once at a socket, as a shot starts its weapon's flame and smoke: it plays out at an emitter
/// of its own, which leaves the scene once its particles have died.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldHostEffect {
  pub socket: WorldHostSocket,
  /// The `particles.xr` effect or group it plays.
  pub particles: Arc<str>,
  /// Whether it follows the socket while it plays, as a weapon's flame does (`UpdateFlameParticles`), rather than
  /// staying where it started, as its smoke does.
  pub is_following: bool,
}
