use std::time::Duration;

/// Window's next image, acquired before the frame read its cameras, with the time spent waiting for it.
pub(crate) struct AcquiredImage {
  /// Acquired image; `None` when the surface gave none, so the frame skips the window rather than wait again.
  pub image: Option<wgpu::SurfaceTexture>,
  /// Time the swapchain delayed the frame's start, reported in the acquire phase but not in the render thread time.
  pub wait: Duration,
}
