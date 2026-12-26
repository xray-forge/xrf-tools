/// Two-dimensional texture that a feature keeps across frames, with its view.
pub(crate) struct FrameTexture {
  pub texture: wgpu::Texture,
  pub view: wgpu::TextureView,
}

impl FrameTexture {
  /// Creates a texture with one level, at least one texel a side, usable as a render target and a binding besides
  /// `usage`.
  pub(crate) fn new(
    device: &wgpu::Device,
    label: &str,
    (width, height): (u32, u32),
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
  ) -> Self {
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size: wgpu::Extent3d {
        width: width.max(1),
        height: height.max(1),
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING | usage,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });

    Self {
      view: texture.create_view(&Default::default()),
      texture,
    }
  }

  pub(crate) fn get_size(&self) -> (u32, u32) {
    let size: wgpu::Extent3d = self.texture.size();

    (size.width, size.height)
  }
}
