use xrf_error::XrfResult;
use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::effects::display_blend::display_blend_area::DisplayBlendArea;
use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Lays a layer of display values over the linear scene in place, reading the scene only where the layer was drawn in
/// (`frame/display_blend.wgsl`). `DisplayBlendFeature` places it in the frame.
pub(crate) struct DisplayBlendPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipeline: PipelineSet<wgpu::ComputePipeline>,
}

impl DisplayBlendPass {
  /// Pixels the shader's workgroup takes a side.
  pub(crate) const WORKGROUP: u32 = 8;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let layout: wgpu::BindGroupLayout = DisplayBlendParameters::create_layout(source.device);

    Ok(Self {
      pipeline: PipelineSet::new(source.cache, Self::create_pipeline(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      layout,
    })
  }

  /// Rebuilds the pipeline after a shader library reload (`PipelineSet::refresh`), keeping the old one when it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipeline.refresh(source.cache, || {
      Self::create_pipeline(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Display blend rejected, drawing with the last one: {error}");
    }
  }

  /// Lays the layer of `parameters` over their scene within each of `rects`, which must not overlap.
  pub(crate) fn record(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &DisplayBlendParameters,
    rects: &[RenderRect],
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);

    for rect in rects {
      pass.set_immediates(0, bytemuck::bytes_of(&DisplayBlendArea::from(rect)));
      pass.dispatch_workgroups(
        rect.width.div_ceil(Self::WORKGROUP),
        rect.height.div_ceil(Self::WORKGROUP),
        1,
      );
    }
  }

  fn create_pipeline(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<wgpu::ComputePipeline> {
    source.get_compute_pipeline(
      &ComputePipelineDescription::new("layer over scene", "frame/display_blend", "cs_lay_over_scene")
        .with_bind_group_layouts(&[Some(view_layout), Some(layout)])
        .with_immediate_size(size_of::<DisplayBlendArea>() as u32),
    )
  }
}
