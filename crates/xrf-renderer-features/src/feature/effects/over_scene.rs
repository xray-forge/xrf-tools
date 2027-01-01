use xrf_renderer_core::{FrameGraph, GraphColorAttachment, GraphDepthAttachment, RasterPassBuilder};
use xrf_renderer_scene::ViewTargetHandles;

/// Adds a raster pass that blends over the scene and tests against its depth without writing it.
pub(crate) fn add_over_scene<'g, 'a>(
  graph: &'g mut FrameGraph<'a>,
  targets: ViewTargetHandles,
  name: &'static str,
) -> RasterPassBuilder<'g, 'a> {
  graph
    .add_raster_pass(name)
    .color(GraphColorAttachment::new(targets.scene, wgpu::LoadOp::Load))
    .depth(GraphDepthAttachment::new_read_only(targets.depth))
}
