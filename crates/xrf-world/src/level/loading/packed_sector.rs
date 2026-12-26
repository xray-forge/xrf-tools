use xrf_renderer_contract::StaticSector;

use crate::level::streaming::surface_tally::SurfaceTally;

/// Sector packed for the renderer, with its geometry converted to the scene's form and measured by surface.
pub(crate) struct PackedSector {
  pub sector: StaticSector,
  pub tally: SurfaceTally,
}
