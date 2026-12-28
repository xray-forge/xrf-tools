use xrf_renderer_core::StagingBuffer;

use crate::scene::texture::staged_level::StagedLevel;

/// GPU texture whose levels are in staging buffers, waiting for its copies to be recorded on a frame's encoder
/// (`record`).
///
/// Loader threads fill the buffers without locking the queue, so the render thread only records copies.
pub(crate) struct StagedTexture {
  texture: wgpu::Texture,
  pages: Vec<StagingBuffer>,
  levels: Vec<StagedLevel>,
}

impl StagedTexture {
  pub(crate) fn new(texture: wgpu::Texture, pages: Vec<StagingBuffer>, levels: Vec<StagedLevel>) -> Self {
    Self { texture, pages, levels }
  }

  /// Returns the texture its levels are copied into.
  pub(crate) fn get_texture(&self) -> &wgpu::Texture {
    &self.texture
  }

  /// Returns the size of the staging buffers in bytes.
  pub(crate) fn get_staging_bytes(&self) -> u64 {
    self.pages.iter().map(StagingBuffer::get_size).sum()
  }

  /// Returns the bytes its texture takes on the GPU, over every level and layer in whole blocks.
  pub(crate) fn get_bytes(&self) -> u64 {
    let format: wgpu::TextureFormat = self.texture.format();
    let (block_width, block_height) = format.block_dimensions();
    let block_bytes: u64 = u64::from(format.block_copy_size(None).unwrap_or(0));

    (0..self.texture.mip_level_count())
      .map(|level| {
        let extent: wgpu::Extent3d = self.texture.size().mip_level_size(level, self.texture.dimension());

        u64::from(extent.width.div_ceil(block_width))
          * u64::from(extent.height.div_ceil(block_height))
          * u64::from(extent.depth_or_array_layers)
          * block_bytes
      })
      .sum()
  }

  /// Records the copies of every staged level on `encoder`, which must be submitted before a draw samples the texture,
  /// and gives the staging buffers back once they are done.
  pub(crate) fn record(self, encoder: &mut wgpu::CommandEncoder) {
    let (_, block_height) = self.texture.format().block_dimensions();

    for level in &self.levels {
      for rows in &level.rows.pieces {
        encoder.copy_buffer_to_texture(
          wgpu::TexelCopyBufferInfo {
            buffer: &rows.buffer,
            layout: wgpu::TexelCopyBufferLayout {
              offset: rows.offset,
              bytes_per_row: Some(level.bytes_per_row),
              rows_per_image: None,
            },
          },
          wgpu::TexelCopyTextureInfo {
            texture: &self.texture,
            mip_level: level.mip_level,
            origin: wgpu::Origin3d {
              x: 0,
              y: rows.first * block_height,
              z: level.layer,
            },
            aspect: wgpu::TextureAspect::All,
          },
          wgpu::Extent3d {
            width: level.width,
            height: rows.count * block_height,
            depth_or_array_layers: 1,
          },
        );
      }
    }

    for page in self.pages {
      page.recall(encoder);
    }
  }
}
