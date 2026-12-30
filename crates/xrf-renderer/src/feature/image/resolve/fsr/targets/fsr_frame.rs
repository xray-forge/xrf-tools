use crate::frame::targets::frame_texture::FrameTexture;

/// FSR targets that the next frame reads.
///
/// At the drawn size they are the nearest depth around each texel, the luma, each texel's trust in the history, and the
/// last four lumas; at the viewport's size, the history with its colour and locks.
pub(crate) struct FsrFrame {
  pub dilated_depth: FrameTexture,
  pub luma: FrameTexture,
  pub accumulation: FrameTexture,
  pub luma_history: FrameTexture,
  pub history: FrameTexture,
}
