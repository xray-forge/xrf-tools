use xrf_math::glam::Vec4;

use crate::feature::effects::rain::shadow::rain_shadow_shape::RainShadowShape;

/// Windows and shapes of the top-down maps: the rain shadow map, the level's surface, and the window of its water.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TopDownWindows {
  pub cover: Vec4,
  pub cover_shape: RainShadowShape,
  pub surface: Vec4,
  pub surface_shape: Vec4,
  pub water: Vec4,
}
