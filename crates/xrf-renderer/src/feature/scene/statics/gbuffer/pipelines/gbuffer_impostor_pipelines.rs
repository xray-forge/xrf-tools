use xrf_error::XrfResult;
use xrf_renderer_core::RenderPipelineDescription;

use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_depth_test::GBufferDepthTest;
use crate::frame::readback::pick_target::PickTarget;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;

/// Pipelines of the impostors' draw and pick. A quad may face either way, so neither culls a face.
pub(in crate::feature::scene::statics::gbuffer) struct GBufferImpostorPipelines {
  pub draw: wgpu::RenderPipeline,
  pub pick: wgpu::RenderPipeline,
}

impl GBufferImpostorPipelines {
  /// Creates the pipelines over the camera's, the textures' and the impostors' layouts.
  pub(in crate::feature::scene::statics::gbuffer) fn create(
    source: PipelineSource<'_>,
    [view, texture, impostors]: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<Self> {
    let create =
      |fragment: &'static str, targets: Vec<Option<wgpu::ColorTargetState>>| -> XrfResult<wgpu::RenderPipeline> {
        source.get_render_pipeline(
          &RenderPipelineDescription::new("static impostors", "static/impostor", "vs_impostor")
            .with_fragment(fragment)
            .with_bind_group_layouts(&[Some(view), Some(texture), Some(impostors)])
            .with_depth_stencil(GBufferDepthTest::NEAREST.to_state())
            .with_targets(targets),
        )
      };

    Ok(Self {
      // An impostor has no relief.
      draw: create("fs_impostor", ViewTargets::get_gbuffer_targets().to_vec())?,
      pick: create("fs_pick_impostor", vec![Some(PickTarget::FORMAT.into())])?,
    })
  }
}
