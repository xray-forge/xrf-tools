/// Image that a window's frame is composed into.
pub(crate) enum WindowImage {
  /// Swapchain image, presented once drawn.
  Swapchain(wgpu::SurfaceTexture),
  /// Own image of a window that is not visible, never presented.
  Offscreen(wgpu::Texture),
}

impl WindowImage {
  pub(crate) fn create_view(&self) -> wgpu::TextureView {
    let texture: &wgpu::Texture = match self {
      Self::Swapchain(image) => &image.texture,
      Self::Offscreen(image) => image,
    };

    texture.create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// Presents a swapchain image, once the work drawing it is submitted to `queue`; an offscreen one is only dropped.
  pub(crate) fn present(self, queue: &wgpu::Queue) {
    if let Self::Swapchain(image) = self {
      xrf_profiler::scope!("present");

      queue.present(image);
    }
  }
}
