/// Rain shadow map reduced level by level, from half its size down to one texel. Each texel holds the lowest and the
/// highest depth of the cover under it, which tells the wetting whether anything, or everything, is covered around a
/// point.
pub(crate) struct CoverPyramid {
  /// Side of its first level, in texels.
  pub size: u32,
  pub levels: u32,
  /// View of every level, for the wetting.
  pub view: wgpu::TextureView,
  /// View of each level alone, for its reduction.
  pub level_views: Vec<wgpu::TextureView>,
}

impl CoverPyramid {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rg32Float;

  /// Creates the pyramid of a cover `resolution` texels across, a power of two.
  pub(crate) fn new(device: &wgpu::Device, label: &str, resolution: u32) -> Self {
    let size: u32 = (resolution / 2).max(1);
    let levels: u32 = size.ilog2() + 1;
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size: wgpu::Extent3d {
        width: size,
        height: size,
        depth_or_array_layers: 1,
      },
      mip_level_count: levels,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let level_views: Vec<wgpu::TextureView> = (0..levels)
      .map(|level| {
        texture.create_view(&wgpu::TextureViewDescriptor {
          base_mip_level: level,
          mip_level_count: Some(1),
          ..Default::default()
        })
      })
      .collect();

    Self {
      size,
      levels,
      view: texture.create_view(&Default::default()),
      level_views,
    }
  }

  /// Returns the side of a level, in texels.
  pub(crate) fn get_level_size(&self, level: u32) -> u32 {
    (self.size >> level).max(1)
  }
}
