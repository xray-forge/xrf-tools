use xrf_visual::SectorPackage;

use crate::level::streaming::surface_tally::SurfaceTally;

/// One sector packed for the renderer, with what its surfaces draw.
pub(crate) struct PackedSector {
  pub package: SectorPackage,
  pub tally: SurfaceTally,
}
