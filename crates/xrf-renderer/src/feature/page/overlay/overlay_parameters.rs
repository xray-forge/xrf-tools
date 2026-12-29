use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::image::present::present_uniform::PresentUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings the overlays read from a viewport's frame: its depth, which hides them behind the scene, its place in the
/// window, and its lighting, which places the sun.
#[derive(PassParameters)]
#[parameters(group = 1)]
pub(crate) struct OverlayParameters {
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[uniform]
  pub present: UniformBinding<PresentUniform>,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
}
