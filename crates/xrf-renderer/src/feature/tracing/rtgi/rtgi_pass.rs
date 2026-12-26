use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::context::gpu_requirements::can_trace;
use crate::feature::lighting::bitmask::vbao::vbao_pass::VbaoPass;
use crate::feature::tracing::rtgi::rtgi_parameters::RtgiParameters;
use crate::feature::tracing::view_tlas::trace_parameters::TraceParameters;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_into;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Traces the indirect light at the frame's size for DLSS ray reconstruction to denoise (`frame/rtgi`): one ray per
/// pixel, cosine-weighted about its normal, traced against the level's geometry by hardware ray query.
///
/// A hit is lit as the reflections light one, and the output matches that of the screen-space bounce's filter. Nothing
/// is traced on a device without ray queries.
pub(crate) struct RtgiPass {
  view_layout: wgpu::BindGroupLayout,
  sky_layout: wgpu::BindGroupLayout,
  /// Layouts of the pass, the trace and the texture cache, on a device with ray queries.
  layouts: Option<[wgpu::BindGroupLayout; 3]>,
  pipeline: PipelineSet<Option<wgpu::RenderPipeline>>,
}

impl RtgiPass {
  /// Distance each point's ray went in metres, zero where it met nothing.
  pub(crate) const HITS: wgpu::TextureFormat = wgpu::TextureFormat::R16Float;

  /// Groups of the sky, the scene's trace and the texture cache.
  const SKY_GROUP: u32 = 2;
  const TRACE_GROUP: u32 = 3;
  const TEXTURE_GROUP: u32 = 4;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    sky_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layouts: Option<[wgpu::BindGroupLayout; 3]> = can_trace(device).then(|| {
      [
        RtgiParameters::create_layout(device),
        TraceParameters::create_layout(device),
        texture_layout.clone(),
      ]
    });

    Ok(Self {
      pipeline: PipelineSet::new(
        source.cache,
        Self::create_pipeline(source, view_layout, sky_layout, layouts.as_ref())?,
      ),
      view_layout: view_layout.clone(),
      sky_layout: sky_layout.clone(),
      layouts,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when it
  /// fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipeline.refresh(source.cache, || {
      Self::create_pipeline(source, &self.view_layout, &self.sky_layout, self.layouts.as_ref())
    }) {
      log::error!("RTGI rejected, tracing with the last one: {error}");
    }
  }

  /// Returns whether the device has ray queries, so the pass traces.
  pub(crate) fn is_traced(&self) -> bool {
    self.layouts.is_some()
  }

  /// Traces the frame's points into the pass's light and hit distance targets.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &RtgiParameters<'_>,
    sky: &SkyParameters<'_>,
    trace: &TraceParameters<'_>,
    textures: &wgpu::BindGroup,
  ) {
    let Some(pipeline) = &*self.pipeline else {
      return;
    };

    context.bind(parameters);
    context.bind(sky);
    context.bind(trace);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(Self::TEXTURE_GROUP, textures, &[]);
    pass.draw(0..3, 0..1);
  }

  fn create_pipeline(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    sky_layout: &wgpu::BindGroupLayout,
    layouts: Option<&[wgpu::BindGroupLayout; 3]>,
  ) -> XrfResult<Option<wgpu::RenderPipeline>> {
    let Some([own_layout, trace_layout, texture_layout]) = layouts else {
      return Ok(None);
    };
    let mut groups: [Option<&wgpu::BindGroupLayout>; 5] = [None; 5];

    groups[0] = Some(view_layout);
    groups[1] = Some(own_layout);
    groups[Self::SKY_GROUP as usize] = Some(sky_layout);
    groups[Self::TRACE_GROUP as usize] = Some(trace_layout);
    groups[Self::TEXTURE_GROUP as usize] = Some(texture_layout);

    create_fullscreen_pipeline_into(
      source,
      "frame/rtgi",
      "fs_rtgi",
      &groups,
      &[Some(VbaoPass::LIGHT.into()), Some(Self::HITS.into())],
    )
    .map(Some)
  }
}
