use xrf_renderer_contract::StaticSector;
use xrf_visual::SectorSkip;

/// Sector of a level ready for the renderer, with what could not be read of it.
#[derive(Debug)]
pub struct ImportedSector {
  pub sector: StaticSector,
  /// Visuals left out of it; empty for every level measured.
  pub skipped: Vec<SectorSkip>,
}
