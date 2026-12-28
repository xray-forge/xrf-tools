use xrf_renderer_core::UniformBinding;

use crate::feature::effects::rain::shadow::rain_shadow_textures::RainShadowTextures;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::feature::weather::wet::wet_uniform::WetUniform;

/// What the level surface's passes read beside their own maps: the rain shadow map and the wet surfaces' settings, where
/// the frame has them, and the water, whose waves are lifted by it.
#[derive(Clone, Copy)]
pub(crate) struct LevelSurfaceInputs<'r> {
  pub cover: Option<RainShadowTextures>,
  pub wet: Option<UniformBinding<WetUniform>>,
  pub water: &'r WaterUniform,
}
