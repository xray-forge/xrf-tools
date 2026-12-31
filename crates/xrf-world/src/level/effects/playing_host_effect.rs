use xrf_renderer_contract::RenderEmitter;
use xrf_renderer_core::ProxyHandle;

use crate::host::object::world_host_anchor::WorldHostAnchor;

/// Playing effect of a host: its emitter, and the anchor it follows, if any.
pub(crate) struct PlayingHostEffect {
  pub emitter: ProxyHandle<RenderEmitter>,
  pub following: Option<WorldHostAnchor>,
}
