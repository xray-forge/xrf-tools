/// The translucency pass's pipelines, each list one a layout or a batch.
pub(crate) struct TranslucencyPipelines {
  /// One a translucent batch, in `StaticBatch::list_translucent` order.
  pub translucency: Vec<wgpu::RenderPipeline>,
  /// One a wall mark batch, in `StaticBatch::list_wallmarks` order.
  pub wallmarks: Vec<wgpu::RenderPipeline>,
  /// One a layout, in `StaticLayout::ALL` order, for the distortion.
  pub distortion: Vec<wgpu::RenderPipeline>,
  /// One a batch of either translucent class, in `TranslucencyPass::list_selectable` order, for the selection's mark.
  pub selection: Vec<wgpu::RenderPipeline>,
}
