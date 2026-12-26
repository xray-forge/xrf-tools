use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::weather::fog::fog_scattering_parameters::FogScatteringParameters;
use crate::feature::weather::fog::fog_scattering_stage::FogScatteringStage;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Scatters light in the height fog.
///
/// The finished scene is blurred down to a quarter of its size and back up to half. The blur is then blended into the
/// scene where fog lies and the blur is brighter, into a target that becomes the scene.
pub(crate) struct FogScatteringPass {
  layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  /// `smp_rtlinear`: linear filtering, clamped to the edge.
  sampler: wgpu::Sampler,
  pipelines: PipelineSet<FogScatteringPipelines>,
}

impl FogScatteringPass {
  /// Format of the blurs: eight bits a channel, as in the engine.
  pub(crate) const BLURRED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = FogScatteringParameters::create_layout(device);
    let pipelines: FogScatteringPipelines = Self::create_pipelines(source, view_layout, &layout)?;

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, pipelines),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("fog scattering"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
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
      log::error!("Fog scattering rejected, scattering with the last one: {error}");
    }
  }

  /// Returns the sampler that the stages bind in their parameters.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Draws one `stage` into the target of the pass.
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &FogScatteringParameters<'_>,
    stage: FogScatteringStage,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(match stage {
      FogScatteringStage::Quarter | FogScatteringStage::Half => &self.pipelines.blur,
      FogScatteringStage::Scattering => &self.pipelines.scatter,
    });
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<FogScatteringPipelines> {
    let layouts: [Option<&wgpu::BindGroupLayout>; 2] = [Some(view_layout), Some(layout)];
    let create = |fragment: &'static str, format: wgpu::TextureFormat| {
      create_fullscreen_pipeline(source, "frame/fog_scattering", fragment, &layouts, format)
    };

    Ok(FogScatteringPipelines {
      blur: create("fs_scatter_blur", Self::BLURRED)?,
      scatter: create("fs_scattering", ViewTargets::SCENE)?,
    })
  }
}

/// Pipelines of the scattering: the blurs, and the scattering over the scene.
struct FogScatteringPipelines {
  blur: wgpu::RenderPipeline,
  scatter: wgpu::RenderPipeline,
}
