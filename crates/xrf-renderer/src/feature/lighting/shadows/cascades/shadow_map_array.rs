/// Layers of reversed depth at one size, seen from the sun: the whole array as it is sampled, and each layer alone as a
/// cascade draws into it.
pub(crate) struct ShadowMapArray {
  pub resolution: u32,
  /// Every layer, as the sun samples them.
  pub view: wgpu::TextureView,
  /// Each layer alone, as its cascade draws into it.
  pub layers: Vec<wgpu::TextureView>,
}

impl ShadowMapArray {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

  pub(crate) fn new(
    device: &wgpu::Device,
    resolution: u32,
    layers: u32,
    label: &'static str,
    usage: wgpu::TextureUsages,
  ) -> Self {
    let resolution: u32 = Self::get_clamped_resolution(device, resolution);
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size: wgpu::Extent3d {
        width: resolution,
        height: resolution,
        depth_or_array_layers: layers,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage,
      view_formats: &[],
    });
    let views: Vec<wgpu::TextureView> = (0..layers)
      .map(|layer| {
        texture.create_view(&wgpu::TextureViewDescriptor {
          dimension: Some(wgpu::TextureViewDimension::D2),
          base_array_layer: layer,
          array_layer_count: Some(1),
          ..Default::default()
        })
      })
      .collect();

    Self {
      resolution,
      view: texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
      }),
      layers: views,
    }
  }

  /// Whether this array is the size `resolution` asks for, as far as `device` makes one.
  pub(crate) fn is_sized(&self, device: &wgpu::Device, resolution: u32) -> bool {
    self.resolution == Self::get_clamped_resolution(device, resolution)
  }

  /// Texels across an array asked to be `resolution` is made at: at least one, at most what `device` allows.
  fn get_clamped_resolution(device: &wgpu::Device, resolution: u32) -> u32 {
    resolution.clamp(1, device.limits().max_texture_dimension_2d)
  }
}
