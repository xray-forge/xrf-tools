use xrf_error::XrfResult;
use xrf_renderer_core::{ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet};

use crate::feature::scene::statics::cull::cascade_cull_parameters::CascadeCullParameters;
use crate::feature::scene::statics::cull::shadow_cull::ShadowCull;
use crate::feature::scene::statics::cull::static_cull_parameters::StaticCullParameters;
use crate::feature::scene::statics::cull::static_cull_permutation::StaticCullPermutation;
use crate::feature::scene::statics::cull::static_cull_uniform::StaticCullUniform;
use crate::pass::build::compute_grid::ComputeGrid;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// The cull's entry points, in the order its pipelines are held.
const ENTRIES: [&str; 6] = [
  "cs_cull_impostors",
  "cs_cull_singles",
  "cs_cull_rows",
  "cs_clamp_counts",
  "cs_cull_late",
  "cs_clamp_late",
];

/// The entry points culling every sun cascade's cut in one dispatch a phase, in the order its pipelines are held.
const CASCADE_ENTRIES: [&str; 3] = ["cs_cull_cascade_singles", "cs_cull_cascade_rows", "cs_clamp_cascades"];

/// Decides each frame which clusters are drawn, into every batch's run of the visible list: an early phase before the
/// first draw, and a late one testing what the early phase set aside against the depth that draw left.
pub(crate) struct StaticCullPass {
  layout: wgpu::BindGroupLayout,
  cascade_layout: wgpu::BindGroupLayout,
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
    let cascade_layout: wgpu::BindGroupLayout = CascadeCullParameters::create_layout(device);

    Ok(Self {
      pipelines: PipelineSet::new(
        source.cache,
        Self::create_pipelines(source, [view_layout, &layout, &cascade_layout])?,
      ),
      grid: ComputeGrid::new(device),
      view_layout: view_layout.clone(),
      layout,
      cascade_layout,
    })
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, [&self.view_layout, &self.layout, &self.cascade_layout])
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
      (&self.pipelines.camera[0], params.impostor_count),
      (&self.pipelines.camera[1], params.cluster_count),
      (&self.pipelines.camera[2], params.row_count),
      (&self.pipelines.camera[3], StaticBatch::LIST_COUNT as u32),
    ] {
      if count > 0 {
        pass.set_pipeline(pipeline);
        self.grid.dispatch(pass, count.div_ceil(Self::WORKGROUP));
      }
    }
  }

  /// Culls every cluster and row into a shadow's view, its own lists bound, then clamps each batch's count to its run,
  /// into a compute pass several shadows' culls may share.
  pub(crate) fn record_shadow(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &StaticCullParameters,
    params: &StaticCullUniform,
    kind: ShadowCull,
  ) {
    let pipelines: &[wgpu::ComputePipeline; 3] = &self.pipelines.shadows[kind.get_index()];

    context.bind(parameters);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();
    // The single draws are static, so a cull of the movable rows walks the rows alone.
    let singles: u32 = if kind == ShadowCull::Movable {
      0
    } else {
      params.cluster_count
    };

    pass.set_bind_group(0, &view.bind_group, &[]);

    for (pipeline, count) in [
      (&pipelines[0], singles),
      (&pipelines[1], params.row_count),
      (&pipelines[2], StaticBatch::LIST_COUNT as u32),
    ] {
      if count > 0 {
        pass.set_pipeline(pipeline);
        self.grid.dispatch(pass, count.div_ceil(Self::WORKGROUP));
      }
    }
  }

  /// Culls every cluster and row into each sun cascade's cut `cascades` holds at once, each cut's range of the lists
  /// and arguments `parameters` bind, then clamps each cut's batch counts to their runs.
  pub(crate) fn record_cascades(
    &self,
    context: &mut ComputeContext<'_>,
    parameters: &StaticCullParameters,
    cascades: &CascadeCullParameters,
    params: &StaticCullUniform,
  ) {
    context.bind(parameters);
    context.bind(cascades);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    for (pipeline, count) in [
      (&self.pipelines.cascades[0], params.cluster_count),
      (&self.pipelines.cascades[1], params.row_count),
      (&self.pipelines.cascades[2], StaticBatch::LIST_COUNT as u32),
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
    pass.set_pipeline(&self.pipelines.camera[4]);
    pass.dispatch_workgroups_indirect(dispatch, 0);
    pass.set_pipeline(&self.pipelines.camera[5]);
    pass.dispatch_workgroups((StaticBatch::LIST_COUNT as u32).div_ceil(Self::WORKGROUP), 1, 1);
  }

  /// Makes the pipelines over the view's, the cull's and the cascade cuts' layouts.
  fn create_pipelines(
    source: PipelineSource<'_>,
    [view_layout, layout, cascade_layout]: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<StaticCullPipelines> {
    let create = |entry: &'static str, permutation: StaticCullPermutation| -> XrfResult<wgpu::ComputePipeline> {
      source.get_compute_pipeline(
        &ComputePipelineDescription::new(entry, StaticCullPermutation::MODULE, entry)
          .with_permutation(&permutation)
          .with_bind_group_layouts(&[Some(view_layout), Some(layout)]),
      )
    };
    // The cuts' frusta stand in for the view's, so their cull binds no view.
    let create_cascade = |entry: &'static str| -> XrfResult<wgpu::ComputePipeline> {
      source.get_compute_pipeline(
        &ComputePipelineDescription::new(entry, StaticCullPermutation::MODULE, entry)
          .with_permutation(&ShadowCull::Cascade.get_permutation())
          .with_bind_group_layouts(&[None, Some(layout), Some(cascade_layout)]),
      )
    };

    let [impostors, singles, rows, clamp, late, clamp_late] = ENTRIES;
    let create_shadow = |kind: ShadowCull| -> XrfResult<[wgpu::ComputePipeline; 3]> {
      let permutation: StaticCullPermutation = kind.get_permutation();

      Ok([
        create(singles, permutation)?,
        create(rows, permutation)?,
        create(clamp, permutation)?,
      ])
    };
    let camera: StaticCullPermutation = StaticCullPermutation::default();

    Ok(StaticCullPipelines {
      camera: [
        create(impostors, camera)?,
        create(singles, camera)?,
        create(rows, camera)?,
        create(clamp, camera)?,
        create(late, camera)?,
        create(clamp_late, camera)?,
      ],
      shadows: [
        create_shadow(ShadowCull::Cascade)?,
        create_shadow(ShadowCull::LightFace)?,
        create_shadow(ShadowCull::Water)?,
        create_shadow(ShadowCull::Movable)?,
      ],
      cascades: [
        create_cascade(CASCADE_ENTRIES[0])?,
        create_cascade(CASCADE_ENTRIES[1])?,
        create_cascade(CASCADE_ENTRIES[2])?,
      ],
    })
  }
}

/// The cull's pipelines: the camera's phases, then the singles, the rows and the clamp again for each shadow view's
/// kind, and for every sun cascade's cut at once.
struct StaticCullPipelines {
  camera: [wgpu::ComputePipeline; 6],
  /// Pipelines for sun cascade, light face, water and movable row views.
  shadows: [[wgpu::ComputePipeline; 3]; ShadowCull::COUNT],
  cascades: [wgpu::ComputePipeline; 3],
}
