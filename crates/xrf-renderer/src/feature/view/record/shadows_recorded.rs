use xrf_renderer_core::UniformBinding;

use crate::feature::effects::rain::shadow::rain_shadow_textures::RainShadowTextures;
use crate::feature::weather::wet::puddles::level_surface_textures::LevelSurfaceTextures;
use crate::feature::weather::wet::wet_uniform::WetUniform;

/// Output of a view's shadows phase for its lighting: the rain shadow map, present in rain or on wet surfaces, the wet
/// surfaces' uniform, and the level's surface map.
#[derive(Clone, Copy)]
pub(crate) struct ShadowsRecorded {
  pub covers: Option<RainShadowTextures>,
  pub wet: Option<UniformBinding<WetUniform>>,
  pub surface: LevelSurfaceTextures,
}
