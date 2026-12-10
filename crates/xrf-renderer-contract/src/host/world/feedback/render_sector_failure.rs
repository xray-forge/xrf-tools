use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_sector::RenderSector;

/// A sector the scene could not take in, told back to the world that posted it.
#[derive(Clone, Debug)]
pub struct RenderSectorFailure {
  pub handle: ProxyHandle<RenderSector>,
  pub reason: String,
}
