use xrf_renderer_contract::{RenderSector, StaticSector};
use xrf_renderer_core::ProxyHandle;

/// Sector to stage on a loader thread (`SceneSectorStaging`).
pub(crate) struct ScenePostedSector {
  pub handle: ProxyHandle<RenderSector>,
  pub sector: StaticSector,
  /// Whether its acceleration structures are created too, for a level a view traces.
  pub is_traced: bool,
}
