use crate::frame::readback::copied_rows::CopiedRows;
use crate::frame::readback::gpu_readback::GpuReadback;

/// A texture copied whole into a readback buffer: how its rows lie there and the buffer they go into.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ReadbackCopy<'a> {
  pub rows: CopiedRows,
  pub readback: &'a GpuReadback,
}

impl ReadbackCopy<'_> {
  /// Copies `aspect` of `texture`, which is the copy's size, into the buffer; asked back once the copy is submitted.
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
