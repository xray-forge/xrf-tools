use xrf_math::glam::Vec2;

/// Grid of frames in a sprite's texture, numbered along its rows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParticleTextureSheet {
  /// Frames in a row, at least one.
  pub columns: u32,
  /// Size of a frame, as a share of the texture.
  pub frame_size: Vec2,
}
