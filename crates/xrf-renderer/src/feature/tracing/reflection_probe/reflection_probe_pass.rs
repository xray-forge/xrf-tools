use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::tracing::reflection_probe::reflection_probe_parameters::ReflectionProbeParameters;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Lights one face of the reflection probe from the G-buffer the static scene drew into it, the sky behind, into the
/// prefiltered cube's first mip, which the mips after it blur.
pub(crate) struct ReflectionProbePass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::ComputePipeline>,
}

impl ReflectionProbePass {
  /// Invocations a workgroup runs a side, as `shaders/frame/reflection_probe.wgsl` declares them.
  pub(crate) const WORKGROUP: u32 = 8;

  pub(crate) const CULL_PASS: &'static str = "reflection_probe cull";
  pub(crate) const DRAW_PASS: &'static str = "reflection_probe g-buffer";
  pub(crate) const RESOLVE_PASS: &'static str = "reflection_probe resolve";

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = ReflectionProbeParameters::create_layout(device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      layout,
    })
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipeline.refresh(source.cache, || {
      Self::create_pipeline(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Reflection probe rejected, resolving with the last one: {error}");
    }
  }

  /// Resolves one face, `size` texels a side, through the face's camera.
  pub(crate) fn record(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    size: u32,
    parameters: &ReflectionProbeParameters<'_>,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_pipeline(&self.pipeline);
    pass.dispatch_workgroups(size.div_ceil(Self::WORKGROUP), size.div_ceil(Self::WORKGROUP), 1);
  }

  fn create_pipeline(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<wgpu::ComputePipeline> {
    source.get_compute_pipeline(
      &ComputePipelineDescription::new("reflection_probe", "frame/reflection_probe", "cs_resolve")
        .with_bind_group_layouts(&[Some(view_layout), Some(layout)]),
    )
  }
}
