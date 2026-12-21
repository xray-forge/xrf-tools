use xrf_error::XrfResult;
use xrf_renderer_core::{
  ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet, RasterContext, RenderPipelineDescription,
  StorageField, VertexLayout,
};

use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::scene::grass::build::grass_planting_parameters::GrassPlantingParameters;
use crate::feature::scene::grass::build::grass_ring_parameters::GrassRingParameters;
use crate::feature::scene::grass::build::grass_sort_parameters::GrassSortParameters;
use crate::feature::scene::grass::cards::grass_card_dispatch::GrassCardDispatch;
use crate::feature::scene::grass::cards::grass_card_shadow_parameters::GrassCardShadowParameters;
use crate::feature::scene::grass::cards::grass_cards_parameters::GrassCardsParameters;
use crate::feature::scene::grass::draw::grass_compute_pipelines::GrassComputePipelines;
use crate::feature::scene::grass::draw::grass_dispatch::GrassDispatch;
use crate::feature::scene::grass::draw::grass_draw_parameters::GrassDrawParameters;
use crate::feature::scene::grass::draw::grass_draws::GrassDraws;
use crate::feature::scene::grass::draw::grass_occlusion_parameters::GrassOcclusionParameters;
use crate::feature::scene::quad_overdraw::quad_overdraw_pass::QuadOverdrawPass;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::compute_grid::ComputeGrid;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// The planting's entry points, in the order a frame dispatches them: the ring's stale cells ranked and the nearest
/// planted, before the frame's depth; then, against that depth, every current cell culled and what it keeps sorted.
const PLANTING_ENTRIES: [&str; 4] = ["cs_clear_schedule", "cs_rank", "cs_select_band", "cs_decompress"];
const CULLING_ENTRIES: [&str; 2] = ["cs_clear_counts", "cs_cull"];
/// The cards' entry points: laying them out, the window's tufts' triangles counted and summed into each one's first and
/// the cascades' draw of them, every card cleared and each laid out named its tuft; then the cards stood in the layout.
const CARDS_ENTRIES: [&str; 5] = [
  "cs_count_cards",
  "cs_sum_cards",
  "cs_clear_cards",
  "cs_expand_tufts",
  "cs_grass_cards",
];

/// How many of the cards' entry points lay them out.
const CARDS_LAYOUT_ENTRIES: usize = 4;

/// Items the lists hold past which the sort is dispatched over the items kept, read off the GPU, rather than over every
/// item the lists hold. The indirect dispatch costs ~0.02 ms on D3D12, which patches its arguments in a pass of its
/// own; dispatching over the lists costs ~0.035 ms a million items (RTX 5080), so the indirect one wins only past ~1M.
const SORT_INDIRECT_ABOVE: u32 = 1 << 21;

/// Plants the grass around the camera as `CDetailManager` does, on the GPU, and draws a model's tufts at a time into
/// the G-buffer. Its draws bind the texture cache's group at 1, as every static draw does, and their own at 2.
pub(crate) struct GrassPass {
  /// The ring, which the planting, the cull and the cards read at 0.
  ring_layout: wgpu::BindGroupLayout,
  /// The planting's and the cull's lists at 1.
  planting_layout: wgpu::BindGroupLayout,
  draw_layout: wgpu::BindGroupLayout,
  occlusion_layout: wgpu::BindGroupLayout,
  /// The sort's indirect dispatch, which `arrange` alone writes.
  sort_layout: wgpu::BindGroupLayout,
  /// The models' arenas, the wind and the cards, which standing them reads and writes at 1 beside the ring.
  cards_layout: wgpu::BindGroupLayout,
  /// The cards' corners and triangles and the models, which their draw into a sun cascade reads.
  card_shadow_layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  texture_layout: wgpu::BindGroupLayout,
  /// Planting, culling, arranging the draws and sorting the items into them, and standing the cards.
  compute: PipelineSet<GrassComputePipelines>,
  draw: PipelineSet<wgpu::RenderPipeline>,
  /// The tufts' triangles named for the quad overdraw's debug view; none on a device that cannot name them.
  triangle_ids: PipelineSet<Option<wgpu::RenderPipeline>>,
  card_shadow: PipelineSet<wgpu::RenderPipeline>,
  grid: ComputeGrid,
}

impl GrassPass {
  /// Threads a planting workgroup runs.
  pub(crate) const WORKGROUP: u32 = 64;

  /// Bytes one indexed indirect draw takes.
  pub(crate) const DRAW_BYTES: u64 = 20;

  /// # Errors
  ///
  /// Returns an error when a shader does not compose or compile.
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let ring_layout: wgpu::BindGroupLayout = GrassRingParameters::create_layout(device);
    let planting_layout: wgpu::BindGroupLayout = GrassPlantingParameters::create_layout(device);
    let draw_layout: wgpu::BindGroupLayout = GrassDrawParameters::create_layout(device);
    let occlusion_layout: wgpu::BindGroupLayout = GrassOcclusionParameters::create_layout(device);
    let sort_layout: wgpu::BindGroupLayout = GrassSortParameters::create_layout(device);
    let cards_layout: wgpu::BindGroupLayout = GrassCardsParameters::create_layout(device);
    let card_shadow_layout: wgpu::BindGroupLayout = GrassCardShadowParameters::create_layout(device);
    let compute: GrassComputePipelines = Self::create_planting(
      source,
      [
        &ring_layout,
        &planting_layout,
        &occlusion_layout,
        &sort_layout,
        &cards_layout,
      ],
    )?;

    Ok(Self {
      compute: PipelineSet::new(source.cache, compute),
      draw: PipelineSet::new(
        source.cache,
        Self::create_draw(source, [view_layout, texture_layout, &draw_layout])?,
      ),
      triangle_ids: PipelineSet::new(
        source.cache,
        Self::create_triangle_ids(source, [view_layout, texture_layout, &draw_layout])?,
      ),
      card_shadow: PipelineSet::new(
        source.cache,
        Self::create_card_shadow(source, [view_layout, texture_layout, &card_shadow_layout])?,
      ),
      grid: ComputeGrid::new(device),
      view_layout: view_layout.clone(),
      texture_layout: texture_layout.clone(),
      ring_layout,
      planting_layout,
      draw_layout,
      occlusion_layout,
      sort_layout,
      cards_layout,
      card_shadow_layout,
    })
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    let planted: XrfResult = self.compute.refresh(source.cache, || {
      Self::create_planting(
        source,
        [
          &self.ring_layout,
          &self.planting_layout,
          &self.occlusion_layout,
          &self.sort_layout,
          &self.cards_layout,
        ],
      )
    });
    let drawn: XrfResult = self.draw.refresh(source.cache, || {
      Self::create_draw(source, [&self.view_layout, &self.texture_layout, &self.draw_layout])
    });
    let named: XrfResult = self.triangle_ids.refresh(source.cache, || {
      Self::create_triangle_ids(source, [&self.view_layout, &self.texture_layout, &self.draw_layout])
    });
    let cast: XrfResult = self.card_shadow.refresh(source.cache, || {
      Self::create_card_shadow(
        source,
        [&self.view_layout, &self.texture_layout, &self.card_shadow_layout],
      )
    });

    if let Err(error) = planted.and(drawn).and(named).and(cast) {
      log::error!("Grass rejected, drawing with the last: {error}");
    }
  }

  /// Draws the cards that stand into a sun cascade's map the pass draws into, seen by its `view`, as many corners as
  /// `draw` holds.
  pub(crate) fn record_card_shadow(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &GrassCardShadowParameters,
    textures: &wgpu::BindGroup,
    draw: &wgpu::Buffer,
  ) {
    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(&self.card_shadow);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(1, textures, &[]);
    pass.draw_indirect(draw, 0);
  }

  /// Stands the cards, laid out anew first where `dispatch` lays them out: each tuft of the window stood where it is
  /// near the eye.
  pub(crate) fn record_cards(
    &self,
    context: &mut ComputeContext<'_>,
    ring: &GrassRingParameters,
    cards: &GrassCardsParameters,
    dispatch: GrassCardDispatch,
  ) {
    let groups = |count: u32| count.max(1).div_ceil(Self::WORKGROUP);
    let sizes: [u32; 5] = [
      groups(dispatch.cells),
      1,
      groups(if dispatch.is_cleared { dispatch.triangles } else { 0 }),
      groups(dispatch.tufts),
      groups(dispatch.triangles),
    ];
    let kept: usize = if dispatch.is_laid_out { 0 } else { CARDS_LAYOUT_ENTRIES };

    context.bind(ring);
    context.bind(cards);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    for (pipeline, size) in self.compute.cards.iter().zip(sizes).skip(kept) {
      pass.set_pipeline(pipeline);
      self.grid.dispatch(pass, size);
    }
  }

  /// Plants the frame's grass: the ring's stale cells ranked and the nearest planted.
  pub(crate) fn record_plant(
    &self,
    context: &mut ComputeContext<'_>,
    ring: &GrassRingParameters,
    planting: &GrassPlantingParameters,
    dispatch: GrassDispatch,
  ) {
    let groups = |count: u32| count.max(1).div_ceil(Self::WORKGROUP);
    let sizes: [u32; 4] = [
      groups(dispatch.bands),
      groups(dispatch.cells),
      1,
      groups(dispatch.cells),
    ];

    context.bind(ring);
    context.bind(planting);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    for (pipeline, size) in self.compute.planting.iter().zip(sizes) {
      pass.set_pipeline(pipeline);
      self.grid.dispatch(pass, size);
    }
  }

  /// Culls every current cell of the ring by the view and the frame's depth `occlusion`, and sorts what it keeps into a
  /// draw a model.
  pub(crate) fn record_cull(
    &self,
    context: &mut ComputeContext<'_>,
    ring: &GrassRingParameters,
    planting: &GrassPlantingParameters,
    sort: &GrassSortParameters,
    occlusion: &GrassOcclusionParameters,
    dispatch: GrassDispatch,
  ) {
    let groups = |count: u32| count.max(1).div_ceil(Self::WORKGROUP);
    let sizes: [u32; 2] = [groups(dispatch.models + 1), groups(dispatch.cells)];

    context.bind(ring);
    context.bind(planting);
    context.bind(occlusion);

    for (pipeline, size) in self.compute.culling.iter().zip(sizes) {
      let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

      pass.set_pipeline(pipeline);
      self.grid.dispatch(pass, size);
    }

    context.get_pass().set_pipeline(&self.compute.arrange);
    context.bind(sort);
    context.get_pass().dispatch_workgroups(1, 1, 1);
    context.get_pass().set_pipeline(&self.compute.sort);

    // Wide lists sort over the items kept, at a wide radius a hundredth of what they hold; narrow ones over all of
    // them.
    if dispatch.capacity > SORT_INDIRECT_ABOVE {
      let sort_dispatch: &wgpu::Buffer = context.get_buffer(sort.sort_dispatch.get_buffer());

      context.get_pass().dispatch_workgroups_indirect(sort_dispatch, 0);
    } else {
      self.grid.dispatch(context.get_pass(), groups(dispatch.capacity));
    }
  }

  /// Draws every model's tufts the planting sorted into the G-buffer the pass draws into, over what the static draws
  /// left.
  pub(crate) fn record_draw(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &GrassDrawParameters,
    textures: &wgpu::BindGroup,
    draws: &GrassDraws<'_>,
  ) {
    context.bind(parameters);
    Self::record_models(context.get_pass(), &self.draw, view, textures, draws);
  }

  /// Draws every model's tufts again into the triangle ids the pass draws into, over the view's depth: each pixel the
  /// grass shows the tuft's triangle shading it. Nothing on a device that cannot name triangles.
  pub(crate) fn record_triangle_ids(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &GrassDrawParameters,
    textures: &wgpu::BindGroup,
    draws: &GrassDraws<'_>,
  ) {
    let Some(pipeline) = self.triangle_ids.as_ref() else {
      return;
    };

    context.bind(parameters);
    Self::record_models(context.get_pass(), pipeline, view, textures, draws);
  }

  /// One indexed indirect draw a model, the model's index its immediate.
  fn record_models(
    pass: &mut wgpu::RenderPass<'static>,
    pipeline: &wgpu::RenderPipeline,
    view: &ViewBinding,
    textures: &wgpu::BindGroup,
    draws: &GrassDraws<'_>,
  ) {
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.set_bind_group(1, textures, &[]);
    pass.set_vertex_buffer(0, draws.positions.slice(..));
    pass.set_vertex_buffer(1, draws.uvs.slice(..));
    pass.set_index_buffer(draws.indices.slice(..), wgpu::IndexFormat::Uint32);

    for model in 0..draws.models {
      pass.set_immediates(0, bytemuck::bytes_of(&model));
      pass.draw_indexed_indirect(draws.args, u64::from(model) * Self::DRAW_BYTES);
    }
  }

  fn create_planting(
    source: PipelineSource<'_>,
    [
      ring_layout,
      planting_layout,
      occlusion_layout,
      sort_layout,
      cards_layout,
    ]: [&wgpu::BindGroupLayout; 5],
  ) -> XrfResult<GrassComputePipelines> {
    let planting: [Option<&wgpu::BindGroupLayout>; 2] = [Some(ring_layout), Some(planting_layout)];
    let culling: [Option<&wgpu::BindGroupLayout>; 3] =
      [Some(ring_layout), Some(planting_layout), Some(occlusion_layout)];
    let create_in = |module: &'static str, entry: &'static str, layouts: &[Option<&wgpu::BindGroupLayout>]| {
      source
        .get_compute_pipeline(&ComputePipelineDescription::new(entry, module, entry).with_bind_group_layouts(layouts))
    };
    let create =
      |entry: &'static str, layouts: &[Option<&wgpu::BindGroupLayout>]| create_in("grass/planting", entry, layouts);
    let create_all =
      |entries: &[&'static str], layouts: &[Option<&wgpu::BindGroupLayout>]| -> XrfResult<Vec<wgpu::ComputePipeline>> {
        entries.iter().map(|entry| create(entry, layouts)).collect()
      };

    Ok(GrassComputePipelines {
      planting: create_all(&PLANTING_ENTRIES, &planting)?,
      culling: create_all(&CULLING_ENTRIES, &culling)?,
      arrange: create(
        "cs_arrange",
        &[Some(ring_layout), Some(planting_layout), None, Some(sort_layout)],
      )?,
      sort: create("cs_scatter", &culling)?,
      cards: CARDS_ENTRIES
        .iter()
        .map(|entry| create_in("grass/cards", entry, &[Some(ring_layout), Some(cards_layout)]))
        .collect::<XrfResult<_>>()?,
    })
  }

  /// The cards' depth into a sun cascade, cut out by their models' textures from both sides, as the shadows' casters
  /// draw.
  fn create_card_shadow(
    source: PipelineSource<'_>,
    layouts: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<wgpu::RenderPipeline> {
    source.get_render_pipeline(
      &RenderPipelineDescription::new("grass card shadow", "grass/card_shadow", "vs_card_shadow")
        .with_fragment("fs_card_shadow")
        .with_bind_group_layouts(&layouts.map(Some))
        .with_depth_stencil(wgpu::DepthStencilState {
          format: SunShadowMaps::FORMAT,
          depth_write_enabled: Some(true),
          depth_compare: Some(wgpu::CompareFunction::Greater),
          stencil: Default::default(),
          bias: Default::default(),
        }),
    )
  }

  fn create_draw(source: PipelineSource<'_>, layouts: [&wgpu::BindGroupLayout; 3]) -> XrfResult<wgpu::RenderPipeline> {
    // A tuft marches no relief: what the ground under it wrote stands, which the wet pass, wetting terrain alone, reads
    // nowhere grass is drawn.
    let targets: [Option<wgpu::ColorTargetState>; 5] = ViewTargets::get_gbuffer_targets();

    source.get_render_pipeline(
      &Self::describe_tufts(
        RenderPipelineDescription::new("grass", "grass/grass", "vs_grass").with_fragment("fs_grass"),
        layouts,
      )
      .with_depth_stencil(Self::depth_test(true, wgpu::CompareFunction::Greater))
      .with_targets(targets.to_vec()),
    )
  }

  /// Each pixel names its tuft's triangle where its depth is the one kept, as the grass drew it.
  fn create_triangle_ids(
    source: PipelineSource<'_>,
    layouts: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<Option<wgpu::RenderPipeline>> {
    if !source.device.features().contains(wgpu::Features::PRIMITIVE_INDEX) {
      return Ok(None);
    }

    source
      .get_render_pipeline(
        &Self::describe_tufts(
          RenderPipelineDescription::new("grass triangle ids", "grass/triangle_ids", "vs_grass_triangle_id")
            .with_fragment("fs_grass_triangle_id"),
          layouts,
        )
        .with_depth_stencil(Self::depth_test(false, wgpu::CompareFunction::Equal))
        .with_target(QuadOverdrawPass::TRIANGLE_IDS.into()),
      )
      .map(Some)
  }

  /// `description` over the tufts' bindings, their model's index as an immediate, and their models' positions and
  /// coordinates, every face drawn: `CULL_NONE`, as `CDetailManager::Render` draws every tuft.
  fn describe_tufts(
    description: RenderPipelineDescription,
    layouts: [&wgpu::BindGroupLayout; 3],
  ) -> RenderPipelineDescription {
    description
      .with_bind_group_layouts(&layouts.map(Some))
      .with_immediate_size(size_of::<u32>() as u32)
      .with_vertex_layout(VertexLayout::new(
        12,
        wgpu::VertexStepMode::Vertex,
        &wgpu::vertex_attr_array![0 => Float32x3],
      ))
      .with_vertex_layout(VertexLayout::new(
        8,
        wgpu::VertexStepMode::Vertex,
        &wgpu::vertex_attr_array![1 => Float32x2],
      ))
  }

  /// The view's depth tested by `compare`, written where `is_written`.
  fn depth_test(is_written: bool, compare: wgpu::CompareFunction) -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      format: ViewTargets::DEPTH,
      depth_write_enabled: Some(is_written),
      depth_compare: Some(compare),
      stencil: Default::default(),
      bias: Default::default(),
    }
  }
}
