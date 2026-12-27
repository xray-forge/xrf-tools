use std::sync::Arc;

use xrf_renderer_contract::{RenderLevelSource, RenderSector, StaticSector};
use xrf_renderer_core::ProxyHandle;

/// Sector to stage on a loader thread (`LevelSectorStaging`).
pub(crate) struct LevelPostedSector {
  pub handle: ProxyHandle<RenderSector>,
  pub sector: StaticSector,
  /// Source of the level's shader table.
  pub source: Arc<dyn RenderLevelSource>,
  /// Whether its acceleration structures are created too, for a level a view traces.
  pub is_traced: bool,
}
