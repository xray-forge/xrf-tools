use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineMap, RasterContext};

use crate::feature::image::present::present_parameters::PresentParameters;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Draws a viewport's finished scene into its window rectangle, dithered to 8 bits, or one of the scene's targets for a
/// debug view.
pub(crate) struct PresentPass {
  layout: wgpu::BindGroupLayout,
  /// Sampler of the bloom, `smp_rtlinear`: filtered, clamped to the edge.
  bloom_sampler: wgpu::Sampler,
  view_layout: wgpu::BindGroupLayout,
  /// Pipeline per target format, of windows, captures and recordings, built as a window is readied.
  pipelines: PipelineMap<wgpu::TextureFormat, wgpu::RenderPipeline>,
}

impl PresentPass {
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> Self {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = PresentParameters::create_layout(device);

    Self {
      layout,
      bloom_sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("present bloom"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
      view_layout: view_layout.clone(),
      pipelines: PipelineMap::new(source.cache),
    }
  }

  /// Rebuilds the pipeline of every format after a shader reload, keeping the last ones if it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    let layouts: [&wgpu::BindGroupLayout; 2] = [&self.view_layout, &self.layout];

    if let Err(error) = self
      .pipelines
      .refresh(source.cache, |format| Self::create_pipeline(source, layouts, format))
    {
      log::error!("Present shader rejected, drawing with the last one: {error}");
    }
  }

  /// Builds the pipeline for `format`, unless it exists.
  ///
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn prepare(&mut self, source: PipelineSource<'_>, format: wgpu::TextureFormat) -> XrfResult {
    let layouts: [&wgpu::BindGroupLayout; 2] = [&self.view_layout, &self.layout];

    self
      .pipelines
      .prepare(format, |format| Self::create_pipeline(source, layouts, format))
  }

  fn create_pipeline(
    source: PipelineSource<'_>,
    [view_layout, layout]: [&wgpu::BindGroupLayout; 2],
    format: wgpu::TextureFormat,
  ) -> XrfResult<wgpu::RenderPipeline> {
    create_fullscreen_pipeline(
      source,
      "frame/present",
      "fs_present",
      &[Some(view_layout), Some(layout)],
      format,
    )
  }

  /// Returns the sampler of the bloom.
  pub(crate) fn get_bloom_sampler(&self) -> &wgpu::Sampler {
    &self.bloom_sampler
  }

  /// Draws into the window's pass, whose viewport and scissor are already set to the viewport's rectangle.
  ///
  /// Nothing is drawn for a `format` whose pipeline failed to build, which `prepare` reported.
  pub(crate) fn draw(
    &self,
    context: &mut RasterContext<'_>,
    format: wgpu::TextureFormat,
    view: &ViewBinding,
    parameters: &PresentParameters<'_>,
  ) {
    if let Some(pipeline) = self.pipelines.get(&format) {
      context.get_pass().set_pipeline(pipeline);
      context.bind(parameters);

      let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

      pass.set_bind_group(0, &view.bind_group, &[]);
      pass.draw(0..3, 0..1);
    }
  }
}
