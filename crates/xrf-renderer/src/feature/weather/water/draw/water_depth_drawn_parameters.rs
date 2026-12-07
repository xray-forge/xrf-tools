use xrf_renderer_core::{GraphTexture, PassParameters, StorageArrayMut, UniformBinding};

use crate::feature::weather::water::water_uniform::WaterUniform;

/// What the refractive water's depth pass reads and writes beside the scene: the water's uniform, which lifts its
/// waves, the G-buffer's depth its fragments are tested against by hand, and the indirect arguments whose instance count
/// a fragment in front of the scene sets (`WaterIndirectArgs`).
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct WaterDepthDrawnParameters {
  #[binding(1)]
  #[uniform]
  pub water: UniformBinding<WaterUniform>,
  /// The G-buffer's depth, which the depth target was copied from before any water drew.
  #[binding(2)]
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[binding(7)]
  #[storage]
  pub water_drawn: StorageArrayMut<u32>,
}
