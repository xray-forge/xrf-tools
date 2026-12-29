use crate::frame::targets::frame_texture::FrameTexture;

/// Screen-space reflection data one frame writes for the next.
///
/// At the traced size: the reflection and its variance; the surface's world normal and roughness; and the point's
/// distance along the view, the number of frames its reflection holds, the distance through it to what it reflects and
/// the share of it a puddle covers.
/// At the frame's size: the resolved reflection that combine reads.
pub(crate) struct ReflectionFrame {
  pub radiance: FrameTexture,
  pub surface: FrameTexture,
  pub held: FrameTexture,
  pub full: FrameTexture,
}
