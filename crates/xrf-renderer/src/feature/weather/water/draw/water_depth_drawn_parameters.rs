use xrf_renderer_core::{GraphTexture, PassParameters, StorageArrayMut, UniformBinding};

use crate::feature::weather::water::water_uniform::WaterUniform;

/// Bindings of the refractive water's depth pass besides the scene.
///
/// The water's uniform, which lifts its waves, the G-buffer's depth, which the fragments test by hand, and the indirect
/// arguments whose instance count is set by any fragment in front of the scene (`WaterIndirectArgs`).
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct WaterDepthDrawnParameters {
  #[binding(1)]
  #[uniform]
  pub water: UniformBinding<WaterUniform>,
  /// Depth of the G-buffer, from which the depth target was copied before any water was drawn.
  #[binding(2)]
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[binding(7)]
  #[storage]
  pub water_drawn: StorageArrayMut<u32>,
}
