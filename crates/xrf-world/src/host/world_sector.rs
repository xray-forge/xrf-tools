use xrf_renderer_contract::StaticSector;
use xrf_visual::SectorSkip;

/// Sector as a level's source packs it: its geometry for the renderer, and what the source left out of it.
#[derive(Debug)]
pub struct WorldSector {
  pub sector: StaticSector,
  pub skipped: Vec<SectorSkip>,
}
