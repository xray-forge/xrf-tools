use xrf_error::XrfResult;

use crate::feature::effects::rain::draw::rain_pass::RainPass;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;

/// Pipelines that make the refractive streaks' inputs from the shown image.
pub(crate) struct RainBlurPipelines {
  /// Average of the image's blocks into texels at an eighth of its size, then their blur.
  pub blocks: wgpu::RenderPipeline,
  pub blur: wgpu::RenderPipeline,
  /// Full copy of the image.
  pub copy: wgpu::RenderPipeline,
}

impl RainBlurPipelines {
  pub(crate) fn create(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let create = |fragment: &'static str| {
      create_fullscreen_pipeline(source, "frame/rain_blur", fragment, &[Some(layout)], RainPass::LAYER)
    };

    Ok(Self {
      blocks: create("fs_rain_block")?,
      blur: create("fs_rain_blur")?,
      copy: create("fs_rain_copy")?,
    })
  }
}
