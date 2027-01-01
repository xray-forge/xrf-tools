use crate::host::world_sector::WorldSector;
use crate::level::streaming::surface_tally::SurfaceTally;

/// Sector packed for the renderer, with its geometry measured by surface.
pub(crate) struct PackedSector {
  pub packed: WorldSector,
  pub tally: SurfaceTally,
}
