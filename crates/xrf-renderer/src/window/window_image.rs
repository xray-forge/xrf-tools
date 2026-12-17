/// The image a window's frame is composed into.
pub(crate) enum WindowImage {
  /// The one its swapchain gave, presented once drawn.
  Swapchain(wgpu::SurfaceTexture),
  /// Its own, of a window no display shows, presented nowhere.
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

  /// Hands it to the display once the work drawing it is submitted to `queue`, where one shows it.
  pub(crate) fn present(self, queue: &wgpu::Queue) {
    if let Self::Swapchain(image) = self {
      xrf_profiler::scope!("present");

      queue.present(image);
    }
  }
}
