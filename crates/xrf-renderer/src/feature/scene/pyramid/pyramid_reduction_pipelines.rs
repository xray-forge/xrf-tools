/// One reduction's pipelines: the depth into a pyramid's first `DepthPyramidPass::TILE_LEVELS` levels, and a level into
/// up to six above it, both a tile at a time.
pub(crate) struct PyramidReductionPipelines {
  pub from_depth: wgpu::ComputePipeline,
  pub from_level: wgpu::ComputePipeline,
}
