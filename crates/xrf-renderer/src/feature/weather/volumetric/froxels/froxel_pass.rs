use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::weather::volumetric::froxels::froxel_inject_parameters::FroxelInjectParameters;
use crate::feature::weather::volumetric::froxels::froxel_integrate_parameters::FroxelIntegrateParameters;
use crate::feature::weather::volumetric::froxels::froxel_volume::FroxelVolume;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Fills and integrates the froxels of the volumetric lighting.
///
/// The fill computes the light that the sun and the local lights scatter in each froxel, and its extinction, over the
/// history. The integration sums them along the view, and the shafts' composite reads the sum at each pixel's depth.
pub(crate) struct FroxelPass {
  layouts: [wgpu::BindGroupLayout; 3],
  pipelines: PipelineSet<FroxelPipelines>,
  /// Linear sampler of the history, clamped to the edge.
  sampler: wgpu::Sampler,
}

impl FroxelPass {
  /// Workgroup size across and down the grid, as both shaders declare it.
  pub(crate) const WORKGROUP: u32 = 8;

  /// # Errors
  ///
  /// Returns an error when a shader does not compose or compile.
  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layouts: [wgpu::BindGroupLayout; 3] = [
      view_layout.clone(),
      FroxelInjectParameters::create_layout(device),
      FroxelIntegrateParameters::create_layout(device),
    ];

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, &layouts)?),
      layouts,
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("froxels"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
    })
  }

  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipelines
      .refresh(source.cache, || Self::create_pipelines(source, &self.layouts))
    {
      log::error!("Froxels rejected, drawing with the last ones: {error}");
    }
  }

  /// Fills every froxel of the grid.
  pub(crate) fn record_inject(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &FroxelInjectParameters<'_>,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();
    let [width, height, depth] = FroxelVolume::SIZE;

    pass.set_pipeline(&self.pipelines.inject);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.dispatch_workgroups(width.div_ceil(Self::WORKGROUP), height.div_ceil(Self::WORKGROUP), depth);
  }

  /// Integrates every column of the grid along the view.
  pub(crate) fn record_integrate(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &FroxelIntegrateParameters,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();
    let [width, height, _] = FroxelVolume::SIZE;

    pass.set_pipeline(&self.pipelines.integrate);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.dispatch_workgroups(width.div_ceil(Self::WORKGROUP), height.div_ceil(Self::WORKGROUP), 1);
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    [view_layout, inject_layout, integrate_layout]: &[wgpu::BindGroupLayout; 3],
  ) -> XrfResult<FroxelPipelines> {
    let create =
      |module: &'static str, entry: &'static str, layout: &wgpu::BindGroupLayout| -> XrfResult<wgpu::ComputePipeline> {
        source.get_compute_pipeline(
          &ComputePipelineDescription::new(entry, module, entry)
            .with_bind_group_layouts(&[Some(view_layout), Some(layout)]),
        )
      };

    Ok(FroxelPipelines {
      inject: create("frame/froxel_inject", "cs_froxel_inject", inject_layout)?,
      integrate: create("frame/froxel_integrate", "cs_froxel_integrate", integrate_layout)?,
    })
  }
}

/// Pipelines of the froxels: the fill, and the integration along the view.
struct FroxelPipelines {
  inject: wgpu::ComputePipeline,
  integrate: wgpu::ComputePipeline,
}
