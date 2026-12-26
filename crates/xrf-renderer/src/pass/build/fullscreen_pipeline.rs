use xrf_error::XrfResult;
use xrf_renderer_core::{RenderPipelineDescription, ShaderPermutation};

use crate::pass::build::pipeline_source::PipelineSource;

/// Creates a pipeline that draws one triangle over a whole target, with the vertices of `common/fullscreen`. `target`
/// is a format, optionally with a blend.
pub(crate) fn create_fullscreen_pipeline(
  source: PipelineSource<'_>,
  module: &'static str,
  fragment: &'static str,
  layouts: &[Option<&wgpu::BindGroupLayout>],
  target: impl Into<wgpu::ColorTargetState>,
) -> XrfResult<wgpu::RenderPipeline> {
  create_fullscreen_pipeline_into(source, module, fragment, layouts, &[Some(target.into())])
}

/// Creates a fullscreen pipeline that draws into several targets at once.
pub(crate) fn create_fullscreen_pipeline_into(
  source: PipelineSource<'_>,
  module: &'static str,
  fragment: &'static str,
  layouts: &[Option<&wgpu::BindGroupLayout>],
  targets: &[Option<wgpu::ColorTargetState>],
) -> XrfResult<wgpu::RenderPipeline> {
  create_fullscreen_pipeline_with(source, module, fragment, &(), layouts, targets)
}

/// Creates the pipeline of `create_fullscreen_pipeline_into` with the fragment's override constants from `permutation`.
pub(crate) fn create_fullscreen_pipeline_with<P: ShaderPermutation>(
  source: PipelineSource<'_>,
  module: &'static str,
  fragment: &'static str,
  permutation: &P,
  layouts: &[Option<&wgpu::BindGroupLayout>],
  targets: &[Option<wgpu::ColorTargetState>],
) -> XrfResult<wgpu::RenderPipeline> {
  source.get_render_pipeline(
    &RenderPipelineDescription::new(module, module, "vs_fullscreen")
      .with_fragment(fragment)
      .with_permutation(permutation)
      .with_bind_group_layouts(layouts)
      .with_targets(targets.to_vec()),
  )
}
