use xrf_visual::SectorSurface;

/// Surface a sector's records draw with, found again among the scene's when the sector is added.
pub(crate) struct StaticSectorSurface {
  pub surface: SectorSurface,
  /// Whether it is an impostor's atlas rather than an entry of the level's shader table.
  pub is_impostor: bool,
}
