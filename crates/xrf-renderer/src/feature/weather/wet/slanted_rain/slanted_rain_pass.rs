use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::weather::wet::slanted_rain::slanted_rain_parameters::SlantedRainParameters;
use crate::pass::build::pipeline_source::PipelineSource;

/// Finds the shares of the slanted rain that reach the ground and just over it, a texel a column
/// (`frame/slanted_rain.wgsl`).
pub(crate) struct SlantedRainPass {
  layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::ComputePipeline>,
}

impl SlantedRainPass {
  /// Workgroup size along each side, as the shader declares it.
  pub(crate) const WORKGROUP: u32 = 8;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>) -> XrfResult<Self> {
    let layout: wgpu::BindGroupLayout = SlantedRainParameters::create_layout(source.device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, &layout)?),
      layout,
    })
  }

  /// Rebuilds the pipeline after a shader library reload (`PipelineSet::refresh`), keeping the last one when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipeline
      .refresh(source.cache, || Self::create_pipeline(source, &self.layout))
    {
      log::error!("Slanted rain rejected, wetting with the last one: {error}");
    }
  }

  /// Fills a map of `size` texels a side.
  pub(crate) fn record(&self, context: &mut ComputeContext<'_>, size: u32, parameters: &SlantedRainParameters) {
    context.bind(parameters);
    context.get_pass().set_pipeline(&self.pipeline);
    context
      .get_pass()
      .dispatch_workgroups(size.div_ceil(Self::WORKGROUP), size.div_ceil(Self::WORKGROUP), 1);
  }

  fn create_pipeline(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<wgpu::ComputePipeline> {
    source.get_compute_pipeline(
      &ComputePipelineDescription::new("slanted rain", "frame/slanted_rain", "cs_slanted_rain")
        .with_bind_group_layouts(&[Some(layout)]),
    )
  }
}
