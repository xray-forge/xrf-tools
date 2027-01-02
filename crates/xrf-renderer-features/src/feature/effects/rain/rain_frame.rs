use xrf_math::glam::{Vec2, Vec4};
use xrf_renderer_contract::{RenderRainDropsMode, RenderRainfall, RenderWind};

/// Per-frame inputs of the rain: the weather's rainfall and the drop mode, the wind and its gusts, the cover's
/// placement, the offset of the drops' square from the eye, and the splash model's index count.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RainFrame<'a> {
  pub rain: &'a RenderRainfall,
  pub drops: RenderRainDropsMode,
  pub wind: RenderWind,
  /// Metres a second the gusts add to the wind that tilts the drops.
  pub gust: f32,
  /// Window and shape of the rain shadow map.
  pub window: Vec4,
  pub cover_shape: Vec4,
  pub aim: Vec2,
  pub splash_indices: u32,
}
