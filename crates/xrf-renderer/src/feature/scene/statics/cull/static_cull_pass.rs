use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::scene::statics::cull::shadow_cull_dispatch::ShadowCullDispatch;
use crate::feature::scene::statics::cull::shadow_cull_parameters::ShadowCullParameters;
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::pass::build::compute_grid::ComputeGrid;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// The module the cull's pipelines are made of.
const MODULE: &str = "static/cull";

/// Decides each frame which clusters are drawn, into every batch's run of the visible list: for the camera an early
/// phase before the first draw, and a late one testing what the early phase set aside against the depth that draw left;
/// for shadow views one phase, a group of a view's shadow views at once.
pub(crate) struct StaticCullPass {
  layout: wgpu::BindGroupLayout,
  shadow_layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<StaticCullPipelines>,
  grid: ComputeGrid,
}

impl StaticCullPass {
  /// Invocations a cull workgroup runs, as `shaders/static/cull.wgsl` declares them.
  pub(crate) const WORKGROUP: u32 = 64;

  pub(crate) fn new(source: PipelineSource<'_>, view_layout: &wgpu::BindGroupLayout) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = StaticCullParameters::create_layout(device);
    let shadow_layout: wgpu::BindGroupLayout = ShadowCullParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(
        source.cache,
        Self::create_pipelines(source, [view_layout, &layout, &shadow_layout])?,
      ),
      grid: ComputeGrid::new(device),
      view_layout: view_layout.clone(),
      layout,
      shadow_layout,
    })
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, [&self.view_layout, &self.layout, &self.shadow_layout])
    }) {
      log::error!("Static cull rejected, culling with the last one: {error}");
    }
  }

  /// Decides each impostor's level of detail, culls every cluster and row by it, then clamps each batch's count to its
  /// run and sizes the late phase.
  pub(crate) fn record_early(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &StaticCullParameters,
    params: &StaticCullUniform,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_bind_group(0, &view.bind_group, &[]);

    for (pipeline, count) in [
      (&self.pipelines.impostors, params.impostor_count),
      (&self.pipelines.singles, params.cluster_count),
      (&self.pipelines.rows, params.row_count),
      (&self.pipelines.clamp, StaticBatch::LIST_COUNT as u32),
    ] {
      if count > 0 {
        pass.set_pipeline(pipeline);
        self.grid.dispatch(pass, count.div_ceil(Self::WORKGROUP));
      }
    }
  }

  /// Culls every cluster and row into each shadow view of a `group` at once (`ShadowCulls::add_cull_pass`), each view's
  /// range of the lists and arguments it binds, then clamps each view's batch counts to their runs. The single draws are
  /// static, so where no view keeps what is static the rows are walked alone.
  pub(crate) fn record_shadows(
    &self,
    context: &mut ComputeContext<'_>,
    group: &ShadowCullDispatch,
    params: &StaticCullUniform,
  ) {
    context.bind(&group.lists);
    context.bind(&group.views);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();
    let singles: u32 = if group.has_static { params.cluster_count } else { 0 };

    for (pipeline, count) in [
      (&self.pipelines.shadow_singles, singles),
      (&self.pipelines.shadow_rows, params.row_count),
      (&self.pipelines.clamp_shadows, StaticBatch::LIST_COUNT as u32),
    ] {
      if count > 0 {
        pass.set_pipeline(pipeline);
        self.grid.dispatch(pass, count.div_ceil(Self::WORKGROUP));
      }
    }
  }

  /// Copies how many workgroups the late phase takes, as many as the early phase set aside, where its dispatch reads
  /// them.
  pub(crate) fn record_late_dispatch(
    &self,
    encoder: &mut wgpu::CommandEncoder,
    late: &wgpu::Buffer,
    dispatch: &wgpu::Buffer,
  ) {
    encoder.copy_buffer_to_buffer(
      late,
      StaticCullScratch::LATE_DISPATCH_OFFSET,
      dispatch,
      0,
      size_of::<wgpu::util::DispatchIndirectArgs>() as u64,
    );
  }

  /// Tests what the early phase set aside again, then clamps the late counts.
  pub(crate) fn record_late(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &StaticCullParameters,
    dispatch: &wgpu::Buffer,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_pipeline(&self.pipelines.late);
    pass.dispatch_workgroups_indirect(dispatch, 0);
    pass.set_pipeline(&self.pipelines.clamp_late);
    pass.dispatch_workgroups((StaticBatch::LIST_COUNT as u32).div_ceil(Self::WORKGROUP), 1, 1);
  }

  /// Makes the pipelines over the view's, the cull's and the shadow views' layouts.
  fn create_pipelines(
    source: PipelineSource<'_>,
    [view_layout, layout, shadow_layout]: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<StaticCullPipelines> {
    let create = |entry: &'static str| -> XrfResult<wgpu::ComputePipeline> {
      source.get_compute_pipeline(
        &ComputePipelineDescription::new(entry, MODULE, entry)
          .with_bind_group_layouts(&[Some(view_layout), Some(layout)]),
      )
    };
    // The shadow views' frusta stand in for the camera's, so their cull binds no camera.
    let create_shadow = |entry: &'static str| -> XrfResult<wgpu::ComputePipeline> {
      source.get_compute_pipeline(
        &ComputePipelineDescription::new(entry, MODULE, entry).with_bind_group_layouts(&[
          None,
          Some(layout),
          Some(shadow_layout),
        ]),
      )
    };

    Ok(StaticCullPipelines {
      impostors: create("cs_cull_impostors")?,
      singles: create("cs_cull_singles")?,
      rows: create("cs_cull_rows")?,
      clamp: create("cs_clamp_counts")?,
      late: create("cs_cull_late")?,
      clamp_late: create("cs_clamp_late")?,
      shadow_singles: create_shadow("cs_cull_shadow_singles")?,
      shadow_rows: create_shadow("cs_cull_shadow_rows")?,
      clamp_shadows: create_shadow("cs_clamp_shadows")?,
    })
  }
}

/// The cull's pipelines: the camera's early phases, its late ones, and those culling several shadow views in one
/// dispatch each.
struct StaticCullPipelines {
  impostors: wgpu::ComputePipeline,
  singles: wgpu::ComputePipeline,
  rows: wgpu::ComputePipeline,
  clamp: wgpu::ComputePipeline,
  late: wgpu::ComputePipeline,
  clamp_late: wgpu::ComputePipeline,
  shadow_singles: wgpu::ComputePipeline,
  shadow_rows: wgpu::ComputePipeline,
  clamp_shadows: wgpu::ComputePipeline,
}
