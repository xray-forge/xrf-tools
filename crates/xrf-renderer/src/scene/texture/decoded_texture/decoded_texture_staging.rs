use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::{BufferInit, GpuErrorScopes};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::staged_level::StagedLevel;
use crate::scene::texture::staged_texture::StagedTexture;

impl DecodedTexture {
  /// Makes a texture of its first `layers` on the GPU, sampled and copied to and used for `usage` besides, and writes
  /// every level of them into a staging buffer, each row padded to the copy alignment, for the copies a frame records.
  /// Safe on any thread: it holds no lock of the queue while it copies.
  ///
  /// # Errors
  ///
  /// Returns an error when the device refuses the texture, is out of memory or is lost.
  pub(crate) fn stage_layers(
    &self,
    device: &wgpu::Device,
    label: &str,
    layers: u32,
    usage: wgpu::TextureUsages,
  ) -> XrfResult<StagedTexture> {
    let scopes: GpuErrorScopes = GpuErrorScopes::push(device);
    let size: wgpu::Extent3d = wgpu::Extent3d {
      width: self.width,
      height: self.height,
      depth_or_array_layers: layers,
    };
    let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
      label: Some(label),
      size,
      mip_level_count: self.levels.len() as u32,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: self.format,
      usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST | usage,
      view_formats: &[],
      texture_binding_view_dimension: None,
    });
    let (block_width, block_height) = self.format.block_dimensions();
    let block_bytes: u32 = self.format.block_copy_size(None).unwrap_or(4);
    let mut levels: Vec<StagedLevel> = Vec::with_capacity(self.levels.len());
    let mut offset: u64 = 0;

    for level in 0..self.levels.len() as u32 {
      let physical: wgpu::Extent3d = size
        .mip_level_size(level, wgpu::TextureDimension::D2)
        .physical_size(self.format);
      let tight: u32 = physical.width / block_width * block_bytes;
      let bytes_per_row: u32 = tight.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
      let rows_per_image: u32 = physical.height / block_height;

      levels.push(StagedLevel {
        mip_level: level,
        offset,
        bytes_per_row,
        rows_per_image,
        extent: wgpu::Extent3d {
          depth_or_array_layers: layers,
          ..physical
        },
      });
      offset += u64::from(bytes_per_row) * u64::from(rows_per_image) * u64::from(layers);
    }

    let staging: XrfResult<wgpu::Buffer> = BufferInit::stage(device, label, offset, |mapped| {
      for (staged, bytes) in levels.iter().zip(&self.levels) {
        let tight: usize = (staged.extent.width / block_width * block_bytes) as usize;
        let rows: usize = (staged.rows_per_image * layers) as usize;

        // A level's bytes hold every layer's rows in turn, the first `layers` of them read.
        for (row, source) in bytes.chunks_exact(tight).take(rows).enumerate() {
          let start: usize = staged.offset as usize + row * staged.bytes_per_row as usize;

          mapped.slice(start..start + tight).copy_from_slice(source);
        }
      }
    });

    // Told first: it names why, where a buffer that could not be written does not.
    if let Some(error) = scopes.pop() {
      return Err(XrfError::internal(format!("The GPU refused it: {error}")));
    }

    Ok(StagedTexture::new(texture, staging?, levels))
  }
}
