use xrf_renderer_core::ProxyHandle;

use crate::host::world::handle::render_sector::RenderSector;

/// Sector that the scene could not take in.
#[derive(Clone, Debug)]
pub struct RenderSectorFailure {
  pub handle: ProxyHandle<RenderSector>,
  pub reason: String,
}
