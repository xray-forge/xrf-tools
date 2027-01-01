use xrf_math::glam::Vec2;

/// Grid of frames in a sprite's texture, numbered along its rows from the top left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderParticleTextureSheet {
  /// Frames in a row, at least one.
  pub columns: u32,
  /// Size of a frame, as a share of the texture.
  pub frame_size: Vec2,
}
