use std::time::Duration;

/// Inputs of one frame for DLSS super resolution.
pub struct DlssInputs<'a> {
  /// Rendered frame, at the render size.
  pub color: &'a wgpu::TextureView,
  /// Reversed depth: one at the near plane.
  pub depth: &'a wgpu::TextureView,
  /// Motion of each pixel back to its position in the previous frame, at the render size; `motion_scale` converts it to
  /// render pixels.
  pub motion: &'a wgpu::TextureView,
  pub motion_scale: [f32; 2],
  /// Offset of this frame's samples within their pixels, in render pixels.
  pub jitter: [f32; 2],
  /// Render size in pixels, within the upscaler's range.
  pub render: (u32, u32),
  /// Storage texture DLSS writes the upscaled frame to, at the output size.
  pub output: &'a wgpu::TextureView,
  /// Whether to discard the history, on the first frame or after a cut.
  pub is_reset: bool,
  /// Time since the previous frame, by which DLSS weighs its history.
  pub frame_time: Duration,
  /// Scale already applied to the frame's colour, one for none.
  ///
  /// DLSS divides it out, so a history kept at another frame's scale still matches.
  pub pre_exposure: f32,
}

impl DlssInputs<'_> {
  /// Returns the views NGX reads.
  #[cfg(xrf_dlss_sdk)]
  pub(crate) fn get_read(&self) -> Vec<&wgpu::TextureView> {
    vec![self.color, self.depth, self.motion]
  }
}
