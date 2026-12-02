use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::effects::rain::shadow::rain_shadow_textures::RainShadowTextures;
use crate::feature::weather::wet::wet_uniform::WetUniform;

/// What a view's shadows phase hands the lighting: the rain shadow map where it rains or the surfaces are wet, the wet
/// surfaces' uniform, and the level's surface as the wetting reads it (its lowest heights, its puddles and its water),
/// dry stand-ins where none is drawn.
#[derive(Clone, Copy)]
pub(crate) struct ShadowsRecorded {
  pub covers: Option<RainShadowTextures>,
  pub wet: Option<UniformBinding<WetUniform>>,
  pub surface: [GraphTexture; 3],
}
