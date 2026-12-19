use crate::scene::texture::staged_level::StagedLevel;

/// A texture made on the GPU whose levels were written into a host-visible staging buffer off the render thread, waiting
/// for its copies to be recorded on a frame's encoder (`record`). The bytes are copied into the buffer with no lock of
/// the queue held, so loader threads fill buffers side by side and the render thread only records copies: the staging
/// pattern engines upload asynchronously with.
pub(crate) struct StagedTexture {
  texture: wgpu::Texture,
  staging: wgpu::Buffer,
  levels: Vec<StagedLevel>,
}

impl StagedTexture {
  pub(crate) fn new(texture: wgpu::Texture, staging: wgpu::Buffer, levels: Vec<StagedLevel>) -> Self {
    Self {
      texture,
      staging,
      levels,
    }
  }

  /// The texture its levels are copied into.
  pub(crate) fn get_texture(&self) -> &wgpu::Texture {
    &self.texture
  }

  /// Records copying every staged level into its texture on `encoder`, which must be submitted before a draw samples
  /// it; the staging buffer is let go once the GPU is done with it.
  pub(crate) fn record(self, encoder: &mut wgpu::CommandEncoder) {
    for level in &self.levels {
      encoder.copy_buffer_to_texture(
        wgpu::TexelCopyBufferInfo {
          buffer: &self.staging,
          layout: wgpu::TexelCopyBufferLayout {
            offset: level.offset,
            bytes_per_row: Some(level.bytes_per_row),
            rows_per_image: Some(level.rows_per_image),
          },
        },
        wgpu::TexelCopyTextureInfo {
          texture: &self.texture,
          mip_level: level.mip_level,
          origin: wgpu::Origin3d::ZERO,
          aspect: wgpu::TextureAspect::All,
        },
        level.extent,
      );
    }
  }
}
