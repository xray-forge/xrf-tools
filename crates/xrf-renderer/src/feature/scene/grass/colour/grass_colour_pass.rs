use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::scene::grass::colour::grass_colour_parameters::GrassColourParameters;
use crate::pass::build::pipeline_source::PipelineSource;

/// Averages each detail model's solid texels into the colour a traced hit on grassed ground blends towards
/// (`grass/colours`), one workgroup a model.
///
/// It runs every traced frame, a few thousand reads a model, so it follows textures as they stream in.
pub(crate) struct GrassColourPass {
  layout: wgpu::BindGroupLayout,
  texture_layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::ComputePipeline>,
}

impl GrassColourPass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, texture_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = GrassColourParameters::create_layout(device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, &layout, texture_layout)?),
      layout,
      texture_layout: texture_layout.clone(),
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the old ones when it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipeline.refresh(source.cache, || {
      Self::create_pipeline(source, &self.layout, &self.texture_layout)
    }) {
      log::error!("Grass colours rejected, averaging with the last: {error}");
    }
  }

  /// Averages the colours of `models` detail models, reading their textures through the texture cache's group.
  pub(crate) fn record(
    &self,
    context: &mut ComputeContext<'_>,
    parameters: &GrassColourParameters,
    textures: &wgpu::BindGroup,
    models: u32,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(1, textures, &[]);
    pass.dispatch_workgroups(models, 1, 1);
  }

  fn create_pipeline(
    source: PipelineSource<'_>,
    layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<wgpu::ComputePipeline> {
    source.get_compute_pipeline(
      &ComputePipelineDescription::new("grass colours", "grass/colours", "cs_grass_colours")
        .with_bind_group_layouts(&[Some(layout), Some(texture_layout)]),
    )
  }
}
