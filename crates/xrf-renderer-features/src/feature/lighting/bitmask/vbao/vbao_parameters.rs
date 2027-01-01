use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::lighting::bitmask::vbao::vbao_uniform::VbaoUniform;

/// Inputs of a visibility-bitmask stage: the G-buffer, the settings, the previous stage's result and the last frame's
/// history.
///
/// A lit stage also reads the frame's albedo, material and light, the light copied for the search, and the gathered
/// light with its history.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct VbaoParameters {
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub motion_target: GraphTexture,
  #[uniform]
  pub occlusion: UniformBinding<VbaoUniform>,
  #[texture(d2, unfilterable)]
  pub source: GraphTexture,
  #[texture(d2, unfilterable)]
  pub history: GraphTexture,
  #[texture(d2, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub light_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub light_source: GraphTexture,
  #[texture(d2, unfilterable)]
  pub gathered: GraphTexture,
  #[texture(d2, unfilterable)]
  pub light_history: GraphTexture,
  /// View depth of the frame's points under the search's pixels.
  #[texture(d2, unfilterable)]
  pub points: GraphTexture,
}
