use xrf_math::glam::Vec4;

/// Clouds of the two keyframes around the current time (`s_clouds0`, `s_clouds1`).
#[derive(Clone, Debug, PartialEq)]
pub struct RenderClouds {
  /// `clouds_texture` of each keyframe, or `None` for one that names none and draws no clouds.
  pub textures: [Option<String>; 2],
  /// `clouds_color` as the engine holds it: the colour times its multiplier, with the cover in alpha.
  pub color: Vec4,
  /// `clouds_rotation`, in radians around the vertical.
  pub rotation: f32,
}
