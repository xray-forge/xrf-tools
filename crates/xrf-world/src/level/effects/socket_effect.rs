use xrf_renderer::ParticleEmitterProxy;
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_host_socket::WorldHostSocket;

/// An effect a socket started that plays on: its emitter, and the socket it follows, if it follows one.
pub(crate) struct SocketEffect {
  pub emitter: ProxyHandle<ParticleEmitterProxy>,
  pub following: Option<WorldHostSocket>,
}
