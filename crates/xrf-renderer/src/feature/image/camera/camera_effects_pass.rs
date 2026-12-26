use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, RasterContext, RenderPipelineDescription};

use crate::feature::image::camera::camera_effects_parameters::CameraEffectsParameters;
use crate::feature::image::camera::camera_effects_stage::CameraEffectsStage;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;

/// Camera effects over the resolved frame: depth of field, motion blur and the lens, with one cached pipeline per
/// stage.
pub(crate) struct CameraEffectsPass {
  layout: wgpu::BindGroupLayout,
  /// Filtered, clamped to the edge.
  sampler: wgpu::Sampler,
}

impl CameraEffectsPass {
  /// Format of every target, half floats like the scene's.
  pub(crate) const TARGET: wgpu::TextureFormat = ViewTargets::SCENE;

  const MODULE: &'static str = "frame/camera_effects";

  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      layout: CameraEffectsParameters::create_layout(device),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("camera effects"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
    }
  }

  /// Describes the pipelines by stage index.
  pub(crate) fn describe_pipelines(&self) -> [RenderPipelineDescription; CameraEffectsStage::COUNT] {
    CameraEffectsStage::ALL.map(|stage| {
      RenderPipelineDescription::new(stage.get_pass(), Self::MODULE, "vs_fullscreen")
        .with_fragment(stage.get_fragment())
        .with_bind_group_layouts(&[Some(&self.layout)])
        .with_target(wgpu::ColorTargetState::from(Self::TARGET))
    })
  }

  /// Returns the pipelines of `describe_pipelines` from the cache.
  ///
  /// # Errors
  ///
  /// Returns the first stage's error when the module does not compose or wgpu refuses it.
  pub(crate) fn get_pipelines(
    &self,
    source: PipelineSource<'_>,
  ) -> XrfResult<[wgpu::RenderPipeline; CameraEffectsStage::COUNT]> {
    let pipelines: Vec<wgpu::RenderPipeline> = self
      .describe_pipelines()
      .iter()
      .map(|description| source.get_render_pipeline(description))
      .collect::<XrfResult<_>>()?;

    Ok(
      pipelines
        .try_into()
        .unwrap_or_else(|_| unreachable!("one pipeline a stage")),
    )
  }

  /// Returns the sampler the stages read with.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Draws one stage with its `pipeline` into the pass's target.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    pipeline: &wgpu::RenderPipeline,
    parameters: &CameraEffectsParameters<'_>,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.draw(0..3, 0..1);
  }
}
