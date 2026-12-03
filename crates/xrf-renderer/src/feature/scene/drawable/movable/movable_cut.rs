use xrf_renderer_core::GraphBuffer;

use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// Movable objects' cull and draw into one cascade as the frame graph sees them: draw arguments, cull parameters,
/// per-layout draws, and whether the cull runs this frame or its kept lists are drawn as they are.
#[derive(Clone, Copy)]
pub(crate) struct MovableCut {
  pub args: GraphBuffer,
  pub cull: StaticCullParameters,
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
  pub is_culled: bool,
}
