use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;

/// Smoothed copy of one texture, and the upload it was made from.
pub(crate) struct SkyDebandSlot {
  pub reference: String,
  pub upload: WeatherTextureUpload,
  /// View through which the sky reads the copy.
  pub sampled: wgpu::TextureView,
  /// View through which the smoothing writes the copy.
  pub written: wgpu::TextureView,
  /// Whether this frame smooths the copy.
  pub is_due: bool,
  pub is_filled: bool,
}

impl SkyDebandSlot {
  /// Format of every copy.
  const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// Creates a float copy of `upload`, due for smoothing this frame.
  ///
  /// The copy has the size of the upload (of a face, with six faces for a cube) and is read as `dimension`.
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
      // A cube is written as an array, one layer a face.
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
