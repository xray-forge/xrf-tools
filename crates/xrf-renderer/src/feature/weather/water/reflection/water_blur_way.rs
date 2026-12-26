use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::GraphTexture;

use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::reflection::water_blur_uniform::WaterBlurUniform;

/// One direction of the reflection's blur.
pub(crate) struct WaterBlurWay {
  pub name: &'static str,
  pub source: GraphTexture,
  /// Size of the target.
  pub size: (u32, u32),
  pub way: WaterBlurUniform,
  /// Rectangles of the target to blur within.
  pub rects: Vec<RenderRect>,
  /// Indirect arguments of the draw in each rectangle, with no instance when no water is visible this frame.
  pub args: WaterIndirectArgs,
}
