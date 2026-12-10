use crate::feature::scene::pyramid::pyramid_reduction_pipelines::PyramidReductionPipelines;

/// The depth pyramid pass's pipelines: each reduction's, the farthest's then the nearest's; and a rain shadow map's
/// first level, then a level of it into the next.
pub(crate) struct DepthPyramidPipelines {
  pub reductions: [PyramidReductionPipelines; 2],
  pub cover: [wgpu::ComputePipeline; 2],
}
