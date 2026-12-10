use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_model::RenderModel;

/// A spawned model the scene could not take in, told back to the world that posted it.
#[derive(Clone, Debug)]
pub struct RenderModelFailure {
  pub handle: ProxyHandle<RenderModel>,
  pub reason: String,
}
