use crate::scene::texture::weather_texture_upload::WeatherTextureUpload;

/// Float texture for the smoothed copy of a sky picture, filled again for each picture of its size.
pub(crate) struct SkyDebandCopy {
  /// Size of the texture, one face's for a cube.
  pub size: (u32, u32),
  /// View through which the sky reads the copy.
  pub sampled: wgpu::TextureView,
  /// View through which the smoothing writes the copy.
  pub written: wgpu::TextureView,
  /// Whether this frame smooths the copy.
  pub is_due: bool,
  /// Upload the copy is made from; none before the first and after an unsubmitted frame.
  upload: Option<WeatherTextureUpload>,
}

impl SkyDebandCopy {
  /// Format of every copy.
  const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

  /// Creates an empty copy `size` texels large, of a face with six faces for a cube, read as `dimension`.
  pub(crate) fn new(device: &wgpu::Device, size: (u32, u32), dimension: wgpu::TextureViewDimension) -> Self {
    let is_cube: bool = dimension == wgpu::TextureViewDimension::Cube;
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
      size,
      sampled: view(dimension),
      // A cube is written as an array, one layer a face.
      written: view(if is_cube {
        wgpu::TextureViewDimension::D2Array
      } else {
        dimension
      }),
      is_due: false,
      upload: None,
    }
  }

  /// Returns whether the copy is made from `upload`.
  pub(crate) fn is_of(&self, upload: WeatherTextureUpload) -> bool {
    self.upload == Some(upload)
  }

  /// Makes the copy one of `upload`, due for smoothing this frame unless it is already.
  pub(crate) fn hold(&mut self, upload: WeatherTextureUpload) {
    self.is_due = !self.is_of(upload);
    self.upload = Some(upload);
  }

  /// Empties a copy smoothed in a frame that was not submitted, so the next frame smooths it again.
  pub(crate) fn abandon_frame(&mut self) {
    if self.is_due {
      self.upload = None;
    }
  }
}
