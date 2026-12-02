use xrf_renderer_core::GraphBuffer;

use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// The movable objects' cull and draw into one cascade as a frame's graph knows them: its draws' arguments, its cull's
/// parameters and what it draws, layout by layout.
#[derive(Clone, Copy)]
pub(crate) struct MovableCut {
  pub args: GraphBuffer,
  pub cull: StaticCullParameters,
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
}
