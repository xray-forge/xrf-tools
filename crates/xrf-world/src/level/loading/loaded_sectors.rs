use xrf_visual::SectorSize;

use crate::level::loading::sector_load::SectorLoad;

/// What a level loader hands over in one frame: the size of every sector the frame it comes in, which the scene
/// sizes its geometry by before it takes in any, and the sectors packed since, none until the size came.
pub(crate) struct LoadedSectors {
  pub(crate) size: Option<SectorSize>,
  pub(crate) loads: Vec<SectorLoad>,
}
