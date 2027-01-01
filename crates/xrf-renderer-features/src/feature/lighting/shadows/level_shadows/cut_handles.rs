use xrf_renderer_contract::VertexLayout;
use xrf_renderer_core::{GraphBuffer, GraphBufferAccess, RasterPassBuilder};

use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::view::record::view_record::ViewRecord;
use crate::pass::view::view_binding::ViewBinding;

/// A cut's draws in a frame's graph: its view, the buffer and offset of its draw arguments, and its draws by layout.
#[derive(Clone, Copy)]
pub(super) struct CutHandles<'a> {
  pub view: &'a ViewBinding,
  pub args: GraphBuffer,
  pub args_offset: u64,
  pub layouts: [StaticDrawParameters; VertexLayout::COUNT],
}

impl<'a> CutHandles<'a> {
  /// Creates the handles of the cut in `slot` of the view's shadow culls, drawn by `view`.
  pub(super) fn of(record: &ViewRecord<'a>, view: &'a ViewBinding, slot: u32) -> Self {
    let culled = &record.shadow_culls;

    Self {
      view,
      args: culled.args,
      args_offset: culled.get_args_offset(slot),
      layouts: culled.get_layout_draws(&record.statics, slot),
    }
  }

  /// Declares the buffers its draws read on `builder`.
  pub(super) fn declare<'g>(&self, builder: RasterPassBuilder<'g, 'a>) -> RasterPassBuilder<'g, 'a> {
    StaticDraws::declare_layouts(builder.buffer(self.args, GraphBufferAccess::Indirect), &self.layouts)
  }
}
