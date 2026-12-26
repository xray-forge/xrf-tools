use crate::level::loading::packed_sector::PackedSector;

/// Result of packing one sector on a loader thread, or the reason it failed.
pub(crate) struct SectorLoad {
  pub sector: u32,
  pub pack: Result<PackedSector, String>,
}
