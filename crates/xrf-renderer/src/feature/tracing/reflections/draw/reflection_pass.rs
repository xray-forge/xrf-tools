use wgpu::util::DeviceExt;
use xrf_error::XrfResult;
use xrf_renderer_core::{
  ComputeContext, ComputePipelineDescription, PassParameters, PipelineSet, RasterContext, RenderPipelineDescription,
};

use crate::feature::tracing::reflections::draw::denoiser_tile_mask::DenoiserTileMask;
use crate::feature::tracing::reflections::draw::denoiser_tile_mask_draw::DenoiserTileMaskDraw;
use crate::feature::tracing::reflections::draw::denoiser_tile_parameters::DenoiserTileParameters;
use crate::feature::tracing::reflections::draw::reflection_parameters::ReflectionParameters;
use crate::feature::tracing::reflections::draw::reflection_stage::ReflectionStage;
use crate::feature::tracing::reflections::history::reflection_history::ReflectionHistory;
use crate::feature::tracing::reflections::trace::budgeted_trace_outputs::BudgetedTraceOutputs;
use crate::feature::tracing::reflections::trace::denoiser_tile_list::DenoiserTileList;
use crate::feature::tracing::reflections::trace::reflection_trace_out_parameters::ReflectionTraceOutParameters;
use crate::feature::tracing::scene_trace::requests::trace_request_parameters::TraceRequestParameters;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::pass::build::fullscreen_pipeline::create_fullscreen_pipeline_into;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::view::view_binding::ViewBinding;

/// Stochastic screen-space reflections at the size their quality traces at: each glossy pixel's ray scattered by its
/// roughness and walked up and down the frame's nearest depth pyramid, what it met lit; then denoised, the last frame's
/// reflection reprojected, an eighth-size average taken, filtered across the surface and resolved over time into the
/// view's history, which combine reads. A ray the screen does not answer is listed for the scene pass
/// (`SceneTracePass`), which traces such rays alone against the level's static geometry. The denoiser's stages shade
/// only where a tile in which a pixel traces reaches (`DenoiserTileList`, `DenoiserTileMask`).
pub(crate) struct ReflectionPass {
  layouts: ReflectionLayouts,
  pipelines: PipelineSet<ReflectionPipelines>,
  /// What a stage reads in place of a history or a stage before it where there is none: one texel of nothing.
  empty: wgpu::TextureView,
  /// What combine and the debug view read where nothing is traced: one texel marked untraced.
  untraced: wgpu::TextureView,
  /// What the ends view reads while nothing is traced: one texel of no ray.
  no_ends: wgpu::TextureView,
  /// The history's bilinear reads.
  sampler: wgpu::Sampler,
  /// What the denoiser's tile list is reset from each frame (`DenoiserTileList::RESET`).
  tile_reset: wgpu::Buffer,
}

/// The layouts its pipelines bind: the view's, what every pass of it reads and the sky's; the list the trace leaves rays
/// to the scene pass in, and where the trace writes under ray budgets; and the tiles the denoiser's masks mark.
struct ReflectionLayouts {
  view: wgpu::BindGroupLayout,
  parameters: wgpu::BindGroupLayout,
  sky: wgpu::BindGroupLayout,
  requests: wgpu::BindGroupLayout,
  out: wgpu::BindGroupLayout,
  tiles: wgpu::BindGroupLayout,
}

/// The trace, under ray budgets too, the denoiser's four stages (reproject, average, prefilter and resolve), the
/// upscale to full size, and the guide ray reconstruction reads; and the denoiser's tile masks, one a size.
struct ReflectionPipelines {
  trace: wgpu::RenderPipeline,
  trace_budgeted: wgpu::ComputePipeline,
  reproject: wgpu::RenderPipeline,
  average: wgpu::RenderPipeline,
  prefilter: wgpu::RenderPipeline,
  resolve: wgpu::RenderPipeline,
  upscale: wgpu::RenderPipeline,
  guide: wgpu::RenderPipeline,
  traced_mask: wgpu::RenderPipeline,
  average_mask: wgpu::RenderPipeline,
  frame_mask: wgpu::RenderPipeline,
}

impl ReflectionPass {
  /// Each traced pixel's surface: its world normal packed, its roughness, its depth and its frame texel packed.
  pub(crate) const GUIDED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
  /// What the trace writes: what is reflected, then the ray's length in metres, below none where nothing is traced.
  pub(crate) const TRACED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// How each ray ended, a reason's number over 255 (`common/reflection_end.wgsl`), which the ends view colours.
  pub(crate) const ENDS: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
  /// The reprojected history, then how many frames it holds; and its variance.
  pub(crate) const REPROJECTED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const VARIANCE: wgpu::TextureFormat = wgpu::TextureFormat::R32Float;
  /// The eighth-size average, and the prefiltered reflection, then its variance.
  pub(crate) const AVERAGE: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const PREFILTERED: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Traced pixels a side each texel of the average stands for.
  pub(crate) const AVERAGE_RATIO: u32 = 8;
  /// Traced pixels a side each workgroup of the budgeted trace takes (`BUDGET_TILE`).
  pub(crate) const BUDGET_TILE: u32 = 16;
  /// What a stage's target is cleared to where its stage writes the untraced texel there (`UNTRACED`): nothing, and an
  /// alpha of minus one, as `get_untraced` holds.
  pub(crate) const UNTRACED_CLEAR: wgpu::Color = wgpu::Color {
    r: 0.0,
    g: 0.0,
    b: 0.0,
    a: -1.0,
  };
  /// # Errors
  ///
  /// Returns an error when a shader does not compose or compile.
  pub(crate) fn new(
    queue: &wgpu::Queue,
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    sky_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layouts: ReflectionLayouts = ReflectionLayouts {
      view: view_layout.clone(),
      parameters: ReflectionParameters::create_layout(device),
      sky: sky_layout.clone(),
      requests: TraceRequestParameters::create_layout(device),
      out: ReflectionTraceOutParameters::create_layout(device),
      tiles: DenoiserTileParameters::create_layout(device),
    };
    let texel = |label: &str, format: wgpu::TextureFormat, bytes: &[u8]| -> wgpu::TextureView {
      device
        .create_texture_with_data(
          queue,
          &wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
              width: 1,
              height: 1,
              depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
          },
          Default::default(),
          bytes,
        )
        .create_view(&Default::default())
    };

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, Self::create_pipelines(source, &layouts)?),
      layouts,
      // Half floats: nothing, and nothing with an alpha of minus one; then no ray.
      empty: texel("reflections empty", Self::TRACED, bytemuck::cast_slice(&[0u16; 4])),
      untraced: texel(
        "reflections none",
        Self::TRACED,
        bytemuck::cast_slice(&[0u16, 0, 0, 0xbc00]),
      ),
      no_ends: texel("reflection ends none", Self::ENDS, bytemuck::bytes_of(&0.0f32)),
      sampler: device.create_sampler(&wgpu::SamplerDescriptor {
        label: Some("reflection history"),
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
      }),
      tile_reset: device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: Some("reflection denoiser tile reset"),
        contents: bytemuck::cast_slice(&DenoiserTileList::RESET),
        usage: wgpu::BufferUsages::COPY_SRC,
      }),
    })
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipelines
      .refresh(source.cache, || Self::create_pipelines(source, &self.layouts))
    {
      log::error!("Reflections rejected, tracing with the last ones: {error}");
    }
  }

  /// The texel a stage reads where no history or stage before it is bound.
  pub(crate) fn get_empty(&self) -> &wgpu::TextureView {
    &self.empty
  }

  /// The texel combine and the debug view read where nothing is traced.
  pub(crate) fn get_untraced(&self) -> &wgpu::TextureView {
    &self.untraced
  }

  /// The texel the ends view reads while nothing is traced.
  pub(crate) fn get_no_ends(&self) -> &wgpu::TextureView {
    &self.no_ends
  }

  /// The history's bilinear sampler.
  pub(crate) fn get_sampler(&self) -> &wgpu::Sampler {
    &self.sampler
  }

  /// Traces every reflecting pixel's ray over the screen into the targets the pass draws into, listing in `requests`
  /// those it leaves to the scene pass.
  pub(crate) fn record_trace(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &ReflectionParameters<'_>,
    sky: &SkyParameters<'_>,
    requests: &TraceRequestParameters,
  ) {
    context.bind(parameters);
    context.bind(sky);
    context.bind(requests);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.trace);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  /// Traces under ray budgets into the `outputs`' targets, `size` traced pixels across, listing in their requests the
  /// rays it leaves to the scene pass.
  pub(crate) fn record_trace_budgeted(
    &self,
    context: &mut ComputeContext<'_>,
    view: &ViewBinding,
    parameters: &ReflectionParameters<'_>,
    sky: &SkyParameters<'_>,
    outputs: BudgetedTraceOutputs<'_>,
    (width, height): (u32, u32),
  ) {
    context.bind(parameters);
    context.bind(sky);
    context.bind(outputs.requests);
    context.bind(outputs.out);

    let pass: &mut wgpu::ComputePass<'static> = context.get_pass();

    pass.set_pipeline(&self.pipelines.trace_budgeted);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.dispatch_workgroups(width.div_ceil(Self::BUDGET_TILE), height.div_ceil(Self::BUDGET_TILE), 1);
  }

  /// What the denoiser's tile list is reset from each frame (`DenoiserTileList::RESET`).
  pub(crate) fn get_tile_reset(&self) -> &wgpu::Buffer {
    &self.tile_reset
  }

  /// Marks one of the denoiser's tile masks in the depth target the pass draws into: a quad over each tile its list
  /// holds, by the list's indirect arguments.
  pub(crate) fn record_tile_mask(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    draw: &DenoiserTileMaskDraw<'_>,
  ) {
    let pipeline: &wgpu::RenderPipeline = match draw.mask {
      DenoiserTileMask::Traced => &self.pipelines.traced_mask,
      DenoiserTileMask::Average => &self.pipelines.average_mask,
      DenoiserTileMask::Frame => &self.pipelines.frame_mask,
    };

    context.bind(draw.parameters);
    context.bind(&draw.tiles.to_read());

    let args: &wgpu::Buffer = context.get_buffer(draw.tiles.args);
    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw_indirect(args, 0);
  }

  /// Draws one of the denoiser's stages into the targets the pass draws into, where its tile mask lets it through.
  pub(crate) fn record_stage(
    &self,
    context: &mut RasterContext<'_>,
    view: &ViewBinding,
    parameters: &ReflectionParameters<'_>,
    stage: ReflectionStage,
  ) {
    let pipeline: &wgpu::RenderPipeline = match stage {
      ReflectionStage::Reproject => &self.pipelines.reproject,
      ReflectionStage::Average => &self.pipelines.average,
      ReflectionStage::Prefilter => &self.pipelines.prefilter,
      ReflectionStage::Resolve => &self.pipelines.resolve,
      ReflectionStage::Upscale => &self.pipelines.upscale,
      ReflectionStage::Guide => &self.pipelines.guide,
    };

    context.bind(parameters);

    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, &view.bind_group, &[]);
    pass.draw(0..3, 0..1);
  }

  fn create_pipelines(source: PipelineSource<'_>, layouts: &ReflectionLayouts) -> XrfResult<ReflectionPipelines> {
    let traced_layout: [Option<&wgpu::BindGroupLayout>; 4] = [
      Some(&layouts.view),
      Some(&layouts.parameters),
      Some(&layouts.sky),
      Some(&layouts.requests),
    ];
    let budgeted_layout: [Option<&wgpu::BindGroupLayout>; 5] = [
      Some(&layouts.view),
      Some(&layouts.parameters),
      Some(&layouts.sky),
      Some(&layouts.requests),
      Some(&layouts.out),
    ];
    let stage_layout: [Option<&wgpu::BindGroupLayout>; 2] = [Some(&layouts.view), Some(&layouts.parameters)];
    // The masks' tiles take the group past the trace's, its others left gaps.
    let mask_layout: [Option<&wgpu::BindGroupLayout>; 6] = [
      Some(&layouts.view),
      Some(&layouts.parameters),
      None,
      None,
      None,
      Some(&layouts.tiles),
    ];
    // A tile's quad marks its mask; a stage's full-screen triangle, at none, passes only where one did.
    let marked: wgpu::DepthStencilState = wgpu::DepthStencilState {
      format: DenoiserTileMask::FORMAT,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Always),
      stencil: Default::default(),
      bias: Default::default(),
    };
    let tested: wgpu::DepthStencilState = wgpu::DepthStencilState {
      depth_write_enabled: Some(false),
      depth_compare: Some(wgpu::CompareFunction::Less),
      ..marked.clone()
    };
    let create_stage = |stage: ReflectionStage, formats: &[wgpu::TextureFormat]| -> XrfResult<wgpu::RenderPipeline> {
      let targets: Vec<Option<wgpu::ColorTargetState>> = formats.iter().map(|it| Some((*it).into())).collect();

      source.get_render_pipeline(
        &RenderPipelineDescription::new("frame/reflections", "frame/reflections", "vs_fullscreen")
          .with_fragment(stage.get_entry())
          .with_bind_group_layouts(&stage_layout)
          .with_targets(targets)
          .with_depth_stencil(tested.clone()),
      )
    };
    let create_mask = |mask: DenoiserTileMask| -> XrfResult<wgpu::RenderPipeline> {
      source.get_render_pipeline(
        &RenderPipelineDescription::new(mask.get_pass(), "frame/reflections", mask.get_vertex_entry())
          .with_bind_group_layouts(&mask_layout)
          .with_depth_stencil(marked.clone()),
      )
    };

    Ok(ReflectionPipelines {
      trace: create_fullscreen_pipeline_into(
        source,
        "frame/reflections",
        "fs_trace",
        &traced_layout,
        &[Some(Self::TRACED.into()), Some(Self::ENDS.into())],
      )?,
      trace_budgeted: source.get_compute_pipeline(
        &ComputePipelineDescription::new("reflection trace budgeted", "frame/reflections", "cs_trace_budgeted")
          .with_bind_group_layouts(&budgeted_layout),
      )?,
      reproject: create_stage(ReflectionStage::Reproject, &[Self::REPROJECTED, Self::VARIANCE])?,
      average: create_stage(ReflectionStage::Average, &[Self::AVERAGE])?,
      prefilter: create_stage(ReflectionStage::Prefilter, &[Self::PREFILTERED])?,
      resolve: create_stage(
        ReflectionStage::Resolve,
        &[
          ReflectionHistory::RADIANCE_FORMAT,
          ReflectionHistory::SURFACE_FORMAT,
          ReflectionHistory::HELD_FORMAT,
        ],
      )?,
      upscale: create_stage(ReflectionStage::Upscale, &[ReflectionHistory::RADIANCE_FORMAT])?,
      guide: create_stage(ReflectionStage::Guide, &[Self::GUIDED])?,
      traced_mask: create_mask(DenoiserTileMask::Traced)?,
      average_mask: create_mask(DenoiserTileMask::Average)?,
      frame_mask: create_mask(DenoiserTileMask::Frame)?,
    })
  }
}
