use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::weather::wet::wet_uniform::WetUniform;

/// Inputs of the wet look over the normals and the albedo: the depth, the material marks, the patches, the puddled
/// wetting's wet surface (an empty texture for the base wetting), and the settings.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct WetApplyParameters {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub patched: GraphTexture,
  #[texture(d2, unfilterable)]
  pub wet_surface: GraphTexture,
  #[uniform]
  pub wet: UniformBinding<WetUniform>,
}
