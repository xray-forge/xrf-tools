use xrf_math::glam::{Vec2, Vec4};

/// Clouds over a sky: one texture drawn twice, each layer drifting its own way.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RenderClouds {
  /// Two textures the sky's blend goes between; `None` draws no clouds.
  pub textures: [Option<String>; 2],
  /// Colour of the clouds, with their cover in alpha.
  pub color: Vec4,
  /// Turn around the vertical in radians.
  pub rotation: f32,
  /// Drift of each layer over its texture, in repeats of the texture a second.
  ///
  /// The layers stand where the level's clock puts them at this rate, so a change of rate moves them at once.
  pub drift: [Vec2; 2],
}
