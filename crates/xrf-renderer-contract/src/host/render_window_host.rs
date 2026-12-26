#![expect(
  unsafe_code,
  reason = "declares the window-host contract the render thread relies on as an unsafe trait"
)]

/// Window that viewports are drawn into, either native or offscreen for captures.
///
/// The renderer polls it every frame, so the swapchain follows a resize at once and a hidden window is noticed.
///
/// # Safety
///
/// A target returned by `get_surface_target` must name a live window, or a layer drawn in one, until every viewport
/// attached with this host is detached and the render thread has handled that detach, because the renderer presents
/// into it until then. `RenderQueue::wait_handled` returning anything but a timeout confirms it.
pub unsafe trait RenderWindowHost: Send + Sync + 'static {
  /// Returns a key that differs from every other window's and never changes.
  fn get_key(&self) -> u64;

  /// Returns the target from which the render thread makes the window's surface, or `None` for an offscreen window.
  ///
  /// It is the window's own handles where the platform can make a surface from them on any thread, else whatever it can
  /// make one from. An offscreen window is drawn into its own image and never presented. The result must stay the same
  /// for the host's life.
  fn get_surface_target(&self) -> Option<wgpu::SurfaceTargetUnsafe>;

  /// Returns the size of the client area, in device pixels.
  fn get_client_size(&self) -> (u32, u32);

  /// Returns whether the window shows nothing now, being minimised or, where the platform reports it, fully covered.
  ///
  /// An offscreen window is never hidden.
  fn is_hidden(&self) -> bool;

  /// Returns whether each frame waits for the window's next image before it reads the cameras, so they are drawn as
  /// late as possible.
  ///
  /// A frame rate limit is then also timed exactly before it (`FramePacing::LowLatency`). Otherwise the wait comes
  /// after the cameras are read and every view is recorded. The default is false.
  fn is_low_latency(&self) -> bool {
    false
  }
}
