use xrf_error::XrfResult;
use xrf_renderer_contract::RenderRect;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext, RenderPipelineDescription};

use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Converts the scene to display values and back, so what draws in between blends as it is painted, however many layers
/// it stacks (`frame/display_blend.wgsl`). `DisplayBlendFeature` places both conversions in the frame.
pub(crate) struct DisplayBlendPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<DisplayBlendPipelines>,
}

/// Pipelines of the pass, rebuilt together when the shader source changes.
struct DisplayBlendPipelines {
  /// Writes the scene's display values.
  shown: wgpu::RenderPipeline,
  /// Writes display values back into the scene, keeping its alpha.
  scene: wgpu::RenderPipeline,
  /// Writes the scene under a layer of display values.
  laid: wgpu::RenderPipeline,
}

impl DisplayBlendPass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let layout: wgpu::BindGroupLayout = DisplayBlendParameters::create_layout(source.device);

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the old ones when it fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Display blend rejected, drawing with the last one: {error}");
    }
  }

  /// Writes the display values of the scene, the source of `parameters`, within each of `rects`.
  pub(crate) fn record_shown(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &DisplayBlendParameters,
    rects: &[RenderRect],
  ) {
    Self::record(&self.pipelines.shown, context, view, parameters, rects);
  }

  /// Writes the display values, the source of `parameters`, back into the scene within each of `rects`.
  pub(crate) fn record_scene(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &DisplayBlendParameters,
    rects: &[RenderRect],
  ) {
    Self::record(&self.pipelines.scene, context, view, parameters, rects);
  }

  /// Writes the scene, the source of `parameters`, under their layer of display values.
  pub(crate) fn record_laid(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &DisplayBlendParameters,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.laid);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  /// Draws `pipeline` within each of `rects`.
  fn record(
    pipeline: &wgpu::RenderPipeline,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &DisplayBlendParameters,
    rects: &[RenderRect],
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);

    for rect in rects {
      pass.set_scissor_rect(rect.x.cast_unsigned(), rect.y.cast_unsigned(), rect.width, rect.height);
      pass.draw(0..3, 0..1);
    }
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<DisplayBlendPipelines> {
    let create = |label: &'static str,
                  (vertex, fragment): (&'static str, &'static str),
                  write_mask: wgpu::ColorWrites|
     -> XrfResult<wgpu::RenderPipeline> {
      source.get_render_pipeline(
        &RenderPipelineDescription::new(label, "frame/display_blend", vertex)
          .with_fragment(fragment)
          .with_bind_group_layouts(&[Some(view_layout), Some(layout)])
          .with_target(wgpu::ColorTargetState {
            format: ViewTargets::SCENE,
            blend: None,
            write_mask,
          }),
      )
    };

    Ok(DisplayBlendPipelines {
      shown: create("scene to shown", ("vs_shown", "fs_shown"), wgpu::ColorWrites::ALL)?,
      scene: create(
        "shown to scene",
        ("vs_fullscreen", "fs_scene"),
        wgpu::ColorWrites::COLOR,
      )?,
      laid: create("layer over scene", ("vs_fullscreen", "fs_laid"), wgpu::ColorWrites::ALL)?,
    })
  }
}
