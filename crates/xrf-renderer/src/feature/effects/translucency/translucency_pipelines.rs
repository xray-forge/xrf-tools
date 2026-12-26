/// Pipelines of the translucency pass, in lists by layout or by batch.
pub(crate) struct TranslucencyPipelines {
  /// Pipeline of each translucent batch, in `StaticBatch::list_translucent` order.
  pub translucency: Vec<wgpu::RenderPipeline>,
  /// Pipeline of each wall mark batch, in `StaticBatch::list_wallmarks` order.
  pub wallmarks: Vec<wgpu::RenderPipeline>,
  /// Distortion pipeline of each layout, in `StaticLayout::ALL` order.
  pub distortion: Vec<wgpu::RenderPipeline>,
  /// Selection mark pipeline of each batch, in `TranslucencyPass::list_selectable` order.
  pub selection: Vec<wgpu::RenderPipeline>,
}
