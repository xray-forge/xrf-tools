use xrf_math::glam::Vec4;

use crate::feature::effects::rain::shadow::rain_shadow_shape::RainShadowShape;

/// Where the overhead maps stand: the rain shadow map's window and shape, the level's surface's window and shape, and
/// its water's window.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OverheadWindows {
  pub cover: Vec4,
  pub cover_shape: RainShadowShape,
  pub surface: Vec4,
  pub surface_shape: Vec4,
  pub water: Vec4,
}
