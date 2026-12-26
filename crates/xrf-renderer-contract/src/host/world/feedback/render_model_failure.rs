use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_model::RenderModel;

/// Spawned model that the scene could not take in.
#[derive(Clone, Debug)]
pub struct RenderModelFailure {
  pub handle: ProxyHandle<RenderModel>,
  pub reason: String,
}
