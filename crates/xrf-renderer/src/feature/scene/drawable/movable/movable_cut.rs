use xrf_renderer_contract::StaticLayout;
use xrf_renderer_core::GraphBuffer;

use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;

/// Movable objects' draw into one cascade in the frame graph: the culls' draw arguments, the cascade's start in them,
/// and its draws a layout.
#[derive(Clone, Copy)]
pub(crate) struct MovableCut {
  pub args: GraphBuffer,
  pub offset: u64,
  pub layouts: [StaticDrawParameters; StaticLayout::COUNT],
}
