use crate::pass::build::pipeline_source::PipelineSource;

/// Shared inputs every stage builds its passes from: the pipeline source, the upload queue, the common bind group
/// layouts and an empty texel.
#[derive(Clone, Copy)]
pub(crate) struct PassBuild<'a> {
  pub source: PipelineSource<'a>,
  pub queue: &'a wgpu::Queue,
  /// Layout of the view's group, at index 0 of every pass that draws a view.
  pub view: &'a wgpu::BindGroupLayout,
  /// Layout of the cluster bindings of every static draw.
  pub scene: &'a wgpu::BindGroupLayout,
  /// Layout of the bindless textures, at index 1.
  pub texture: &'a wgpu::BindGroupLayout,
  /// Layout of the sky's textures.
  pub sky: &'a wgpu::BindGroupLayout,
  /// Empty texel bound in place of a map that does not read (`FallbackTextures::color`).
  pub nothing: &'a wgpu::TextureView,
}

impl PassBuild<'_> {
  /// Returns the result of a pass built on its own thread, resuming a panic from there.
  pub(crate) fn join<T>(handle: std::thread::ScopedJoinHandle<'_, T>) -> T {
    handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
  }
}
