use xrf_renderer_core::GraphTexture;

use crate::feature::weather::volumetric::froxels::froxels::Froxels;

/// What the volumetric lighting answers for the sun shafts' composite: the shadowed lights' shafts, none where none
/// draws; whether the froxels stand in for both shafts; and the froxels, where they draw.
#[derive(Clone, Copy)]
pub(crate) struct VolumetricShafts {
  pub volumetric_lights: Option<GraphTexture>,
  pub is_froxeled: bool,
  pub froxels: Option<Froxels>,
}
