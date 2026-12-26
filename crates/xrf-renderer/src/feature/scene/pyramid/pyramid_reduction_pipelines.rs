/// Pipelines of one reduction, a tile at a time: the depth into the first `DepthPyramidPass::TILE_LEVELS` levels, and a
/// level into up to six above it.
pub(crate) struct PyramidReductionPipelines {
  pub from_depth: wgpu::ComputePipeline,
  pub from_level: wgpu::ComputePipeline,
}
