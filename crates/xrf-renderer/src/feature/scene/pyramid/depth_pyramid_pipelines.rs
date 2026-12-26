use crate::feature::scene::pyramid::pyramid_reduction_pipelines::PyramidReductionPipelines;

/// Pipelines of the depth pyramid pass: the farthest and the nearest reduction, then a rain shadow map's first level
/// and its further levels.
pub(crate) struct DepthPyramidPipelines {
  pub reductions: [PyramidReductionPipelines; 2],
  pub cover: [wgpu::ComputePipeline; 2],
}
