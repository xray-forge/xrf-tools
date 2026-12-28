use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::weather::volumetric::composite::volumetric_composite_draw::VolumetricCompositeDraw;
use crate::feature::weather::volumetric::composite::volumetric_composite_parameters::VolumetricCompositeParameters;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_into;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Adds the light the froxels scatter after the forward surfaces, as `phase_combine_volumetric` adds the engine's
/// shafts: writes the frame with it into another target, and blends it into the high part.
pub(crate) struct VolumetricCompositePass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<VolumetricCompositePipelines>,
}

impl VolumetricCompositePass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = VolumetricCompositeParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, view_layout, &layout)?),
      view_layout: view_layout.clone(),
      layout,
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.view_layout, &self.layout)
    }) {
      log::error!("Volumetric composite rejected, drawing with the last one: {error}");
    }
  }

  /// Records one `draw` of the composite.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &VolumetricCompositeParameters<'_>,
    draw: VolumetricCompositeDraw,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(match draw {
      VolumetricCompositeDraw::Light => &self.pipelines.light,
      VolumetricCompositeDraw::Display => &self.pipelines.display,
    });
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<VolumetricCompositePipelines> {
    let added: wgpu::BlendComponent = wgpu::BlendComponent {
      src_factor: wgpu::BlendFactor::One,
      dst_factor: wgpu::BlendFactor::One,
      operation: wgpu::BlendOperation::Add,
    };
    let targets: [Option<wgpu::ColorTargetState>; 2] = [
      Some(ViewTargets::SCENE.into()),
      Some(wgpu::ColorTargetState {
        format: ViewTargets::HIGH,
        blend: Some(wgpu::BlendState {
          color: added,
          alpha: added,
        }),
        write_mask: wgpu::ColorWrites::COLOR,
      }),
    ];
    let layouts: [Option<&wgpu::BindGroupLayout>; 2] = [Some(view_layout), Some(layout)];
    let create = |fragment: &'static str| {
      create_fullscreen_pipeline_into(source, "frame/volumetric_composite", fragment, &layouts, &targets)
    };

    Ok(VolumetricCompositePipelines {
      light: create("fs_volumetric_composite_light")?,
      display: create("fs_volumetric_composite_display")?,
    })
  }
}

/// Pipelines of the draws (`VolumetricCompositeDraw`).
struct VolumetricCompositePipelines {
  light: wgpu::RenderPipeline,
  display: wgpu::RenderPipeline,
}
