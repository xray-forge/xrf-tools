use xrf_error::{XrfError, XrfResult};
use xrf_renderer_core::{GpuErrorScopes, StagedLane, StagedLanes, StagingLane, UploadContext};

use crate::scene::texture::decoded_texture::DecodedTexture;
use crate::scene::texture::staged_level::StagedLevel;
use crate::scene::texture::staged_texture::StagedTexture;

impl DecodedTexture {
  /// Creates a GPU texture of its first `layers` with `usage`, and writes every level into staging buffers, with rows
  /// padded to the copy alignment, for a frame to copy.
  ///
  /// Safe on any thread, since it does not lock the queue while copying.
  ///
  /// # Errors
  ///
  /// Returns an error when the device refuses the texture, is out of memory or is lost.
  pub(crate) fn stage_layers(
    &self,
    uploads: &UploadContext,
    label: &str,
    layers: u32,
    usage: wgpu::TextureUsages,
  ) -> XrfResult<StagedTexture> {
    let scopes: GpuErrorScopes = GpuErrorScopes::push(uploads.get_device());
    let size: wgpu::Extent3d = wgpu::Extent3d {
      width: self.width,
      height: self.height,
      depth_or_array_layers: layers,
    };
    let texture: wgpu::Texture = uploads.create_texture(&wgpu::TextureDescriptor {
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
    let mut levels: Vec<StagedLevel> = Vec::with_capacity(self.levels.len() * layers as usize);
    let mut lanes: Vec<StagingLane<'_>> = Vec::with_capacity(levels.capacity());

    for (mip_level, bytes) in (0..).zip(&self.levels) {
      let physical: wgpu::Extent3d = size
        .mip_level_size(mip_level, wgpu::TextureDimension::D2)
        .physical_size(self.format);
      let row: u32 = physical.width / block_width * block_bytes;
      let bytes_per_row: u32 = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
      let layer_bytes: usize = (row * (physical.height / block_height)) as usize;

      // A level holds each layer's rows in turn; only the first `layers` are read.
      for (layer, bytes) in (0..layers).zip(bytes.chunks_exact(layer_bytes)) {
        levels.push(StagedLevel {
          mip_level,
          layer,
          width: physical.width,
          rows: StagedLane::default(),
          bytes_per_row,
        });
        lanes.push(StagingLane {
          bytes,
          size: u64::from(row),
          stride: u64::from(bytes_per_row),
        });
      }
    }

    let staged: XrfResult<StagedLanes> = uploads.stage_lanes(label, &lanes);

    // Reported first, since it names the cause, unlike a failed buffer write.
    if let Some(error) = scopes.pop() {
      return Err(XrfError::internal(format!("The GPU refused it: {error}")));
    }

    let StagedLanes { pages, lanes } = staged?;

    for (level, rows) in levels.iter_mut().zip(lanes) {
      level.rows = rows;
    }

    Ok(StagedTexture::new(texture, pages, levels))
  }
}
