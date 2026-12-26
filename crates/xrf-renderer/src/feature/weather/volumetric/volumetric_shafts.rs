use xrf_renderer_core::GraphTexture;

use crate::feature::weather::volumetric::froxels::froxels::Froxels;

/// Volumetric lighting for the composite of the sun's shafts: the shadowed lights' shafts if any, whether the froxels
/// replace all shafts, and the froxels while they are drawn.
#[derive(Clone, Copy)]
pub(crate) struct VolumetricShafts {
  pub volumetric_lights: Option<GraphTexture>,
  pub is_froxeled: bool,
  pub froxels: Option<Froxels>,
}
