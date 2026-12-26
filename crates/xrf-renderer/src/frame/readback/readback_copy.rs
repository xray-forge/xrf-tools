use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;

/// Copy of a whole texture into a readback buffer, with its row layout.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReadbackCopy<'a> {
  pub rows: CopiedRows,
  pub readback: &'a GpuReadback,
}

impl ReadbackCopy<'_> {
  /// Records the copy of `aspect` of `texture`, which must have the copy's size, to be requested once it is submitted.
  pub(crate) fn encode(self, encoder: &mut wgpu::CommandEncoder, texture: &wgpu::Texture, aspect: wgpu::TextureAspect) {
    self.rows.record(
      encoder,
      wgpu::TexelCopyTextureInfo {
        texture,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect,
      },
      self.readback,
    );
  }
}
