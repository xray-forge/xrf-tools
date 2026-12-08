use xrf_renderer_core::GraphBuffer;

use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::scene::static_scene::geometry::vertex::static_layout::StaticLayout;

/// Movable objects' draw into one cascade as the frame graph sees it: the culls' draw arguments, where the cascade's
/// start, and its per-layout draws.
#[derive(Clone, Copy)]
pub(crate) struct MovableCut {
  pub args: GraphBuffer,
  pub offset: u64,
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
}
