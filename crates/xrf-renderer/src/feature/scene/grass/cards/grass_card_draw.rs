use xrf_renderer_core::ShaderStruct;

use crate::frame::readback::stats_readback::StatsReadback;

/// Draw of the cards, written by `cs_sum_cards`: the cascades' indirect draw, clamped to the capacity, then the
/// unclamped triangle count, read back to size the cards (`GrassCardCapacity`).
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
pub(crate) struct GrassCardDraw {
  pub vertex_count: u32,
  pub instance_count: u32,
  pub first_vertex: u32,
  pub first_instance: u32,
  pub asked: u32,
}

impl GrassCardDraw {
  /// Byte offset of the triangle count asked for, after the indirect arguments.
  pub(crate) const ASKED_OFFSET: u64 = std::mem::offset_of!(Self, asked) as u64;
  /// Size of the draw's buffer in bytes. A stats readback copies a fixed length from `ASKED_OFFSET`, which stays 0 past
  /// the count.
  pub(crate) const BUFFER_BYTES: u64 = Self::ASKED_OFFSET + StatsReadback::BYTES;
}
