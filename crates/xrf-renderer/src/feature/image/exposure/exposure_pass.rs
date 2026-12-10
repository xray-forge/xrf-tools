use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::image::exposure::exposure_parameters::ExposureParameters;
use crate::feature::image::exposure::histogram::exposure_histogram_parameters::ExposureHistogramParameters;
use crate::pass::build::pipeline_source::PipelineSource;

/// `phase_luminance`: measures the scene combine finished, then adapts the scale the next frame's tonemap reads; under
/// linear lighting, a histogram of the scene's light, then the scale brought towards middle grey.
pub(crate) struct ExposurePass {
  layout: wgpu::BindGroupLayout,
  histogram_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<ExposurePipelines>,
  histogram: PipelineSet<ExposurePipelines>,
}

/// One way of exposing: reading the scene's light, then bringing the scale towards what it read.
struct ExposurePipelines {
  measure: wgpu::ComputePipeline,
  adapt: wgpu::ComputePipeline,
}

impl ExposurePipelines {
  /// The engine's, from cells of the high part.
  fn new(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    Ok(Self {
      measure: Self::create(source, layout, "frame/exposure", "cs_measure")?,
      adapt: Self::create(source, layout, "frame/exposure", "cs_adapt")?,
    })
  }

  /// Linear lighting's, from a histogram of the scene's light.
  fn new_histogram(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    Ok(Self {
      measure: Self::create(source, layout, "frame/exposure_histogram", "cs_bin")?,
      adapt: Self::create(source, layout, "frame/exposure_histogram", "cs_settle")?,
    })
  }

  fn create(
    source: PipelineSource<'_>,
    layout: &wgpu::BindGroupLayout,
    shader: &'static str,
    entry: &'static str,
  ) -> XrfResult<wgpu::ComputePipeline> {
    source.get_compute_pipeline(
      &ComputePipelineDescription::new(entry, shader, entry).with_bind_group_layouts(&[Some(layout)]),
    )
  }
}

impl ExposurePass {
  /// Invocations a measuring workgroup runs, as `shaders/frame/exposure.wgsl` declares them.
  pub(crate) const MEASURE_WORKGROUP: u32 = 64;
  /// Invocations a counting workgroup runs each way, and texels each way a counted sample stands for, as
  /// `shaders/frame/exposure_histogram.wgsl` declares them.
  pub(crate) const HISTOGRAM_WORKGROUP: u32 = 16;
  pub(crate) const HISTOGRAM_STRIDE: u32 = 4;

  /// # Errors
  ///
  /// Returns an error when a shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = ExposureParameters::create_layout(device);
    let histogram_layout: wgpu::BindGroupLayout = ExposureHistogramParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, ExposurePipelines::new(source, &layout)?),
      histogram: PipelineSet::new(
        source.cache,
        ExposurePipelines::new_histogram(source, &histogram_layout)?,
      ),
      layout,
      histogram_layout,
    })
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    let measured: XrfResult = self
      .pipelines
      .refresh(source.cache, || ExposurePipelines::new(source, &self.layout));
    let counted: XrfResult = self.histogram.refresh(source.cache, || {
      ExposurePipelines::new_histogram(source, &self.histogram_layout)
    });

    if let Err(error) = measured.and(counted) {
      log::error!("Exposure rejected, adapting with the last one: {error}");
    }
  }

  /// Measures the high part in cells, then adapts the exposure's scale towards what they read.
  pub(crate) fn record(&self, context: &mut ComputeContext<'_>, parameters: &ExposureParameters) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.measure);
    pass.dispatch_workgroups(
      (ExposureFeature::CELLS * ExposureFeature::CELLS).div_ceil(Self::MEASURE_WORKGROUP),
      1,
      1,
    );
    pass.set_pipeline(&self.pipelines.adapt);
    pass.dispatch_workgroups(1, 1, 1);
  }

  /// Counts a `size` scene's light into the histogram, then settles the scale from it.
  pub(crate) fn record_histogram(
    &self,
    context: &mut ComputeContext<'_>,
    parameters: &ExposureHistogramParameters,
    (width, height): (u32, u32),
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();
    let span: u32 = Self::HISTOGRAM_WORKGROUP * Self::HISTOGRAM_STRIDE;

    pass.set_pipeline(&self.histogram.measure);
    pass.dispatch_workgroups(width.div_ceil(span), height.div_ceil(span), 1);
    pass.set_pipeline(&self.histogram.adapt);
    pass.dispatch_workgroups(1, 1, 1);
  }
}
