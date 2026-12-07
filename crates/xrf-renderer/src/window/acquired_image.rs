use std::time::Duration;

/// A window's next image, taken before its frame read the cameras, and how long the swapchain held the frame for it.
pub(crate) struct AcquiredImage {
  /// The image; none where the surface gave none, so the frame skips the window rather than wait for it again.
  pub image: Option<wgpu::SurfaceTexture>,
  /// How long the swapchain kept the frame from starting while it gave the image, counted in the frame's acquire
  /// phase but outside its time on the render thread.
  pub wait: Duration,
}
