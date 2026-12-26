use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext, RenderPipelineDescription};

use crate::feature::lighting::shadows::cascades::sun_shadow_maps::SunShadowMaps;
use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::feature::lighting::shadows::shadow_tile_restore_parameters::ShadowTileRestoreParameters;
use crate::feature::scene::statics::draw::static_draw_permutation::StaticDrawPermutation;
use crate::feature::scene::statics::draw::static_layout_bindings::StaticLayoutBindings;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::toroidal_scroll::toroidal_scroll_parameters::ToroidalScrollParameters;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;

/// Variant of every shadow draw, which leaves out the surfaces that cast none.
const SHADOW_DRAW: StaticDrawPermutation = StaticDrawPermutation {
  is_shadow_draw: true,
  ..StaticDrawPermutation::DEFAULT
};

/// Draws the static scene's casters into one layer of a shadow map, depth only: one indirect draw per batch, with a
/// view's visible clusters as instances.
///
/// Both faces cast, so a surface edge-on to the sun leaks no light.
pub(crate) struct StaticShadowPass {
  view_layout: wgpu::BindGroupLayout,
  layout: wgpu::BindGroupLayout,
  texture_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<StaticShadowPipelines>,
  writer_layouts: DepthWriterLayouts,
}

impl StaticShadowPass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let writer_layouts: DepthWriterLayouts = DepthWriterLayouts {
      restore: ShadowTileRestoreParameters::create_layout(device),
      shift: ToroidalScrollParameters::create_layout(device),
    };
    let pipelines: StaticShadowPipelines =
      Self::create_pipelines(source, view_layout, layout, texture_layout, &writer_layouts)?;

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, pipelines),
      writer_layouts,
      view_layout: view_layout.clone(),
      layout: layout.clone(),
      texture_layout: texture_layout.clone(),
    })
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(
        source,
        &self.view_layout,
        &self.layout,
        &self.texture_layout,
        &self.writer_layouts,
      )
    }) {
      log::error!("Static shadow rejected, casting with the last one: {error}");
    }
  }

  /// Clears one region of the pass's map, or restores it from the static atlas when `restore` is given, and draws the
  /// `casters` of its list into it.
  ///
  /// The rest of the map is kept, and the draw arguments start at their offset.
  pub(crate) fn record_tile(
    &self,
    context: &mut RasterContext<'_>,
    region: [u32; 4],
    restore: Option<&ShadowTileRestoreParameters>,
    draw: StaticLayoutBindings<'_>,
    args: IndirectArgs<'_>,
    casters: ShadowCasters,
  ) {
    match restore {
      Some(restore) => {
        Self::set_region(context, region);
        context.get_pass().set_pipeline(&self.pipelines.restore);
        context.bind(restore);
        context.get_pass().draw(0..3, 0..1);
      }
      None => self.record_clear(context, region),
    }

    self.record_casters(context, draw, args, casters);
  }

  /// Clears one region of the pass's map and limits the draws that follow to it.
  pub(crate) fn record_clear(&self, context: &mut RasterContext<'_>, region: [u32; 4]) {
    Self::set_region(context, region);
    context.get_pass().set_pipeline(&self.pipelines.clear);
    context.get_pass().draw(0..3, 0..1);
  }

  /// Shifts a top-down map that moved from its copy, each texel taking the depth it had where the map covered it
  /// before.
  pub(crate) fn record_shift(&self, context: &mut RasterContext<'_>, shift: &ToroidalScrollParameters) {
    context.get_pass().set_pipeline(&self.pipelines.shift);
    context.bind(shift);
    context.get_pass().draw(0..3, 0..1);
  }

  /// Draws the `casters` of a list into a region of the pass's map, keeping the rest.
  pub(crate) fn record_region(
    &self,
    context: &mut RasterContext<'_>,
    region: [u32; 4],
    draw: StaticLayoutBindings<'_>,
    args: IndirectArgs<'_>,
    casters: ShadowCasters,
  ) {
    Self::set_region(context, region);
    self.record_casters(context, draw, args, casters);
  }

  /// Draws the chosen `casters` of a list, each batch's arguments from the offset `args` starts at. Movable casters past
  /// the map's near plane are clamped onto it.
  pub(crate) fn record_casters(
    &self,
    context: &mut RasterContext<'_>,
    StaticLayoutBindings {
      view,
      layouts,
      textures,
    }: StaticLayoutBindings<'_>,
    args: IndirectArgs<'_>,
    casters: ShadowCasters,
  ) {
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);
    context.get_pass().set_bind_group(1, textures, &[]);

    let pipelines: &[ShadowBatchPipeline] = if casters == ShadowCasters::Movable {
      &self.pipelines.movable
    } else {
      &self.pipelines.batches
    };

    for ShadowBatchPipeline { batch, pipeline } in pipelines.iter().filter(|drawn| casters.has(drawn.batch)) {
      context.bind(&layouts[batch.layout.get_index()]);
      context.get_pass().set_pipeline(pipeline);
      context
        .get_pass()
        .draw_indirect(args.buffer, args.offset + batch.get_args_offset());
    }
  }

  fn create_pipelines(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
    writer_layouts: &DepthWriterLayouts,
  ) -> XrfResult<StaticShadowPipelines> {
    let clamping: wgpu::PrimitiveState = wgpu::PrimitiveState {
      unclipped_depth: source.device.features().contains(wgpu::Features::DEPTH_CLIP_CONTROL),
      ..Default::default()
    };
    let create_batches = |casters: ShadowCasters, primitive: wgpu::PrimitiveState| {
      casters
        .list_batches()
        .map(|batch| {
          let description: RenderPipelineDescription = RenderPipelineDescription::new(
            "static shadow",
            StaticDrawPermutation::MODULE,
            batch.layout.get_vertex_entry(),
          )
          .with_permutation(&SHADOW_DRAW.with_batch(batch))
          .with_bind_group_layouts(&[Some(view_layout), Some(texture_layout), Some(layout)])
          .with_depth_stencil(wgpu::DepthStencilState {
            format: SunShadowMaps::FORMAT,
            depth_write_enabled: Some(true),
            depth_compare: Some(wgpu::CompareFunction::Greater),
            stencil: Default::default(),
            bias: Default::default(),
          })
          .with_primitive(primitive);

          // An opaque caster writes depth alone; a cut-out one runs its alpha test first.
          let pipeline: wgpu::RenderPipeline = source.get_render_pipeline(&if batch.class == StaticClass::CutOut {
            description.with_fragment("fs_shadow_cut_out")
          } else {
            description
          })?;

          Ok(ShadowBatchPipeline { batch, pipeline })
        })
        .collect::<XrfResult<Vec<ShadowBatchPipeline>>>()
    };
    let clear: wgpu::RenderPipeline = source.get_render_pipeline(
      &RenderPipelineDescription::new("shadow tile clear", "common/fullscreen", "vs_fullscreen")
        .with_depth_stencil(Self::get_overwritten_depth()),
    )?;

    Ok(StaticShadowPipelines {
      batches: create_batches(ShadowCasters::All, Default::default())?,
      movable: create_batches(ShadowCasters::Movable, clamping)?,
      clear,
      restore: Self::create_depth_writer(
        source,
        "frame/shadow_tile_restore",
        "shadow tile restore",
        "vs_fullscreen",
        "fs_restore",
        &writer_layouts.restore,
      )?,
      shift: Self::create_depth_writer(
        source,
        "frame/toroidal_scroll",
        "toroidal scroll",
        "vs_fullscreen",
        "fs_shift",
        &writer_layouts.shift,
      )?,
    })
  }

  /// Limits a pass's draws to a region of its map: x, y, width and height in texels.
  pub(crate) fn set_region(context: &mut RasterContext<'_>, [x, y, width, height]: [u32; 4]) {
    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_viewport(x as f32, y as f32, width as f32, height as f32, 0.0, 1.0);
    pass.set_scissor_rect(x, y, width, height);
  }

  /// Creates a pipeline that overwrites a shadow map's depth over its viewport from the textures it binds.
  fn create_depth_writer(
    source: PipelineSource<'_>,
    module: &'static str,
    label: &'static str,
    vertex: &'static str,
    fragment: &'static str,
    layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<wgpu::RenderPipeline> {
    source.get_render_pipeline(
      &RenderPipelineDescription::new(label, module, vertex)
        .with_fragment(fragment)
        .with_bind_group_layouts(&[Some(layout)])
        .with_depth_stencil(Self::get_overwritten_depth()),
    )
  }

  /// Returns the depth state that writes a shadow map's depth whatever stood there.
  fn get_overwritten_depth() -> wgpu::DepthStencilState {
    wgpu::DepthStencilState {
      format: SunShadowMaps::FORMAT,
      depth_write_enabled: Some(true),
      depth_compare: Some(wgpu::CompareFunction::Always),
      stencil: Default::default(),
      bias: Default::default(),
    }
  }
}

/// Pipelines of the shadow pass.
struct StaticShadowPipelines {
  /// Pipeline per batch, clipping at the near plane so a lamp's own housing casts no shadow.
  batches: Vec<ShadowBatchPipeline>,
  /// Pipeline per movable batch, clamping depth at the near plane where the device supports it.
  movable: Vec<ShadowBatchPipeline>,
  /// Clears a tile of an atlas to the far plane.
  clear: wgpu::RenderPipeline,
  /// Restores a tile of the light atlas from the static atlas.
  restore: wgpu::RenderPipeline,
  /// Shifts a top-down map that moved, from its copy.
  shift: wgpu::RenderPipeline,
}

/// Pipeline that draws one batch's casters.
struct ShadowBatchPipeline {
  batch: StaticBatch,
  pipeline: wgpu::RenderPipeline,
}

/// Bind group layouts of the pipelines that write a map's depth from a texture.
struct DepthWriterLayouts {
  restore: wgpu::BindGroupLayout,
  shift: wgpu::BindGroupLayout,
}
