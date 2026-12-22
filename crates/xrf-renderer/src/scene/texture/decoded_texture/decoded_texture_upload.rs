use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::GpuErrorScopes;

use crate::scene::texture::decoded_texture::DecodedTexture;

impl DecodedTexture {
  /// Makes a texture of it on the GPU, every level of every layer written, and answers its view: a cube's, a volume's
  /// slices as an array, or a two dimensional one.
  ///
  /// # Errors
  ///
  /// Returns an error when the device refuses the texture or is out of memory: bound, its view would have the GPU refuse
  /// every draw beside it.
  pub(crate) fn upload(&self, device: &wgpu::Device, queue: &wgpu::Queue, label: &str) -> XrfResult<wgpu::TextureView> {
    let scopes: GpuErrorScopes = GpuErrorScopes::push(device);
    let size: wgpu::Extent3d = wgpu::Extent3d {
      width: self.width,
      height: self.height,
      depth_or_array_layers: self.layers,
    };
    let gpu: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size,
      mip_level_count: self.levels.len() as u32,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: self.format,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let (block_width, block_height) = self.format.block_dimensions();
    let block_bytes: u32 = self.format.block_copy_size(None).unwrap_or(4);

    for (level, bytes) in self.levels.iter().enumerate() {
      let physical: wgpu::Extent3d = size
        .mip_level_size(level as u32, wgpu::TextureDimension::D2)
        .physical_size(self.format);

      queue.write_texture(
        wgpu::TexelCopyTextureInfo {
          texture: &gpu,
          mip_level: level as u32,
          origin: wgpu::Origin3d::ZERO,
          aspect: wgpu::TextureAspect::All,
        },
        bytes,
        wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(physical.width / block_width * block_bytes),
          rows_per_image: Some(physical.height / block_height),
        },
        wgpu::Extent3d {
          depth_or_array_layers: self.layers,
          ..physical
        },
      );
    }

    let view: wgpu::TextureView = gpu.create_view(&wgpu::TextureViewDescriptor {
      dimension: Some(self.get_view_dimension()),
      ..Default::default()
    });

    match scopes.pop() {
      None => Ok(view),
      Some(error) => Err(XrfError::internal(format!("The GPU refused it: {error}"))),
    }
  }
}
