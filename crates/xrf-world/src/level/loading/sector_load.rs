use crate::level::loading::packed_sector::PackedSector;

/// One sector's pack as a loader thread finished it, or why it could not be packed.
pub(crate) struct SectorLoad {
  pub sector: u32,
  pub pack: Result<PackedSector, String>,
}
