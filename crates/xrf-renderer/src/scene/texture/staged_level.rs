/// Where one mip level of a staged texture lies in its staging buffer, and the part of the texture it is copied to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StagedLevel {
  pub mip_level: u32,
  /// Its first byte in the buffer, a multiple of the row alignment.
  pub offset: u64,
  /// Bytes a row of blocks takes in the buffer, padded to `wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`.
  pub bytes_per_row: u32,
  pub rows_per_image: u32,
  /// Its sides rounded up to whole blocks, and the layers copied.
  pub extent: wgpu::Extent3d,
}
