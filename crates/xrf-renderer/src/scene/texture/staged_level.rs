/// Location of a staged mip level in its staging buffer, and the texture region it is copied to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StagedLevel {
  pub mip_level: u32,
  /// Byte offset in the buffer, a multiple of the row alignment.
  pub offset: u64,
  /// Bytes a row of blocks, padded to `wgpu::COPY_BYTES_PER_ROW_ALIGNMENT`.
  pub bytes_per_row: u32,
  pub rows_per_image: u32,
  /// Sides rounded up to whole blocks, and the layers copied.
  pub extent: wgpu::Extent3d,
}
