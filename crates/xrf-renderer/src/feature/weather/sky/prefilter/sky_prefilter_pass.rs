use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::weather::sky::prefilter::sky_prefilter::SkyPrefilter;
use crate::feature::weather::sky::prefilter::sky_prefilter_parameters::SkyPrefilterParameters;
use crate::pass::build::pipeline_source::PipelineSource;

/// Fills the prefiltered sky cube, one mip a dispatch: the first from the sky's cubes, each later one by sampling the
/// mips before it over the GGX lobe of its roughness.
pub(crate) struct SkyPrefilterPass {
  layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::ComputePipeline>,
}

impl SkyPrefilterPass {
  /// Workgroup size along each side, as `shaders/frame/sky_prefilter.wgsl` declares it.
  pub(crate) const WORKGROUP: u32 = 8;

  /// Pass names by mip.
  pub(crate) const PASSES: [&'static str; SkyPrefilter::MOST_LEVELS as usize] = [
    "sky prefilter 0",
    "sky prefilter 1",
    "sky prefilter 2",
    "sky prefilter 3",
    "sky prefilter 4",
    "sky prefilter 5",
    "sky prefilter 6",
    "sky prefilter 7",
    "sky prefilter 8",
  ];
  /// Directions sampled over the lobe for each texel of a blurred mip.
  pub(crate) const SAMPLES: u32 = 32;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = SkyPrefilterParameters::create_layout(device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, &layout)?),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipeline
      .refresh(source.cache, || Self::create_pipeline(source, &self.layout))
    {
      log::error!("Sky prefilter rejected, filling with the last one: {error}");
    }
  }

  /// Fills `faces` faces of one mip, `size` texels a side, starting at the face in its settings.
  pub(crate) fn record(
    &self,
    context: &mut ComputeContext<'_>,
    size: u32,
    faces: u32,
    parameters: &SkyPrefilterParameters<'_>,
  ) {
    context.bind(parameters);
    context.get_pass().set_pipeline(&self.pipeline);
    context
      .get_pass()
      .dispatch_workgroups(size.div_ceil(Self::WORKGROUP), size.div_ceil(Self::WORKGROUP), faces);
  }

  fn create_pipeline(source: PipelineSource<'_>, layout: &wgpu::BindGroupLayout) -> XrfResult<wgpu::ComputePipeline> {
    source.get_compute_pipeline(
      &ComputePipelineDescription::new("sky prefilter", "frame/sky_prefilter", "cs_prefilter")
        .with_bind_group_layouts(&[Some(layout)]),
    )
  }
}
