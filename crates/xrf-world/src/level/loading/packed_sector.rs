use xrf_renderer_contract::StaticSector;

use crate::level::streaming::surface_tally::SurfaceTally;

/// One sector packed for the renderer, its geometry converted as the scene holds it, with what its surfaces draw.
pub(crate) struct PackedSector {
  pub sector: StaticSector,
  pub tally: SurfaceTally,
}
