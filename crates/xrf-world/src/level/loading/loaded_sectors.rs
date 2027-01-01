use xrf_renderer_contract::StaticSectorSize;

use crate::level::loading::sector_load::SectorLoad;

/// Result of a level loader in one frame: the sum of all sector sizes in the frame it is known, by which the scene
/// sizes its geometry, and the sectors packed since the last frame.
pub(crate) struct LoadedSectors {
  pub(crate) size: Option<StaticSectorSize>,
  pub(crate) loads: Vec<SectorLoad>,
}
