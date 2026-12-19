use xrf_visual::SectorMeasure;

use crate::level::loading::sector_load::SectorLoad;

/// What a level loader hands over in one frame: the measure of every sector the frame it comes in, which the scene
/// sizes its geometry by before it takes in any, and the sectors packed since, none until the measure came.
pub(crate) struct SectorIntake {
  pub(crate) measure: Option<SectorMeasure>,
  pub(crate) loads: Vec<SectorLoad>,
}
