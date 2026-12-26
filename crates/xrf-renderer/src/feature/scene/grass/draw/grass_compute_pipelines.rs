/// Compute pipelines of the grass: planting, culling, sorting and the cards.
pub(crate) struct GrassComputePipelines {
  pub planting: Vec<wgpu::ComputePipeline>,
  /// Clears the counts, then culls.
  pub culling: Vec<wgpu::ComputePipeline>,
  pub arrange: wgpu::ComputePipeline,
  pub sort: wgpu::ComputePipeline,
  /// Lays the cards out, then writes them.
  pub cards: Vec<wgpu::ComputePipeline>,
}
