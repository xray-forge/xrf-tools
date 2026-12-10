use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;

/// One texture's smoothed copy, and the upload it was made from.
pub(crate) struct SkyDebandSlot {
  pub reference: String,
  pub upload: WeatherTextureUpload,
  /// The copy as the sky reads it.
  pub sampled: wgpu::TextureView,
  /// The copy as the smoothing writes it.
  pub written: wgpu::TextureView,
  /// Whether this frame smooths it.
  pub is_due: bool,
  pub is_filled: bool,
}

impl SkyDebandSlot {
  /// What every copy holds its texels as.
  const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// A float copy of `upload` at its size (a face's, six faces for a cube), read as `dimension`, smoothed on the frame
  /// it is made.
  pub(crate) fn new(
    device: &wgpu::Device,
    reference: &str,
    upload: WeatherTextureUpload,
    dimension: wgpu::TextureViewDimension,
  ) -> Self {
    let is_cube: bool = dimension == wgpu::TextureViewDimension::Cube;
    let size: (u32, u32) = upload.size;
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("sky debanded"),
      size: wgpu::Extent3d {
        width: size.0,
        height: size.1,
        depth_or_array_layers: if is_cube { 6 } else { 1 },
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: Self::FORMAT,
      usage: wgpu::TextureUsages::STORAGE_BINDING | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let view = |dimension: wgpu::TextureViewDimension| {
      texture.create_view(&wgpu::TextureViewDescriptor {
        label: Some("sky debanded"),
        dimension: Some(dimension),
        ..Default::default()
      })
    };

    Self {
      reference: reference.to_owned(),
      upload,
      sampled: view(dimension),
      // A cube is written a face a layer.
      written: view(if is_cube {
        wgpu::TextureViewDimension::D2Array
      } else {
        dimension
      }),
      is_due: true,
      is_filled: true,
    }
  }
}
