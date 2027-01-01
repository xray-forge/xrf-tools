use xrf_renderer_core::StagedLane;

/// One layer of a mip level in staging buffers, and the texture region it is copied to.
#[derive(Clone, Debug)]
pub(crate) struct StagedLevel {
  pub mip_level: u32,
  pub layer: u32,
  /// Width in texels, rounded up to whole blocks.
  pub width: u32,
  /// Rows of blocks, each at a multiple of `wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`.
  pub rows: StagedLane,
  /// Bytes from one row to the next.
  pub bytes_per_row: u32,
}
