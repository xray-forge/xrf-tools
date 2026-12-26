use xrf_renderer_contract::RenderEmitter;
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_host_socket::WorldHostSocket;

/// Playing effect started at a socket: its emitter, and the socket it follows, if any.
pub(crate) struct SocketEffect {
  pub emitter: ProxyHandle<RenderEmitter>,
  pub following: Option<WorldHostSocket>,
}
