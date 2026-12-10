use xrf_error::XrfResult;

use crate::feature::effects::rain::draw::rain_pass::RainPass;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;

/// What the refractive streaks read and draw over, made of the shown image.
pub(crate) struct RainBlurPipelines {
  /// The image's blocks, each a texel an eighth of its size, then their blur.
  pub blocks: wgpu::RenderPipeline,
  pub blur: wgpu::RenderPipeline,
  /// The image copied whole.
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
