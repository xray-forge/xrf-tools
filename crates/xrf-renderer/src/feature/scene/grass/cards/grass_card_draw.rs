use xrf_renderer_core::ShaderStruct;

use crate::frame::readback::stats_readback::StatsReadback;

/// The cards' draw as `cs_sum_cards` writes it when it lays them out: the cascades' indirect draw of the triangles laid
/// out, as many as the cards hold at most, then how many the layout asked for, past the room too, which a stats readback
/// copies for the cards' room to be sized to (`GrassCards::get_capacity`).
///
/// One buffer rather than two, as Metal binds a pipeline's stage 29 buffers at most and the cards' pipelines bind as
/// many.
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
  /// The byte at which the triangles asked for start, the indirect draw's arguments before them.
  pub(crate) const ASKED_OFFSET: u64 = std::mem::offset_of!(Self, asked) as u64;
  /// Bytes the draw's buffer takes: past the draw's arguments, as many as a stats readback copies from the count
  /// asked, which the shader leaves nought past it.
  pub(crate) const BUFFER_BYTES: u64 = Self::ASKED_OFFSET + StatsReadback::BYTES;
}
