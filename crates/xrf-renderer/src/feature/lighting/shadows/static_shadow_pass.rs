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

/// The variant every shadow draw is built with: it leaves out the surfaces casting none.
const SHADOW_DRAW: StaticDrawPermutation = StaticDrawPermutation {
  is_shadow_draw: true,
  is_inspected: true,
};

/// Draws the static scene's casters into one layer of a shadow's map, depth alone: one indirect draw a batch, a
/// view's visible clusters as instances. Both faces cast, so a surface seen edge on from the sun leaks no light.
pub(crate) struct StaticShadowPass {
  view_layout: wgpu::BindGroupLayout,
  layout: wgpu::BindGroupLayout,
  texture_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<StaticShadowPipelines>,
  writer_layouts: [wgpu::BindGroupLayout; 2],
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

    let writer_layouts: [wgpu::BindGroupLayout; 2] = [
      ShadowTileRestoreParameters::create_layout(device),
      ToroidalScrollParameters::create_layout(device),
    ];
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

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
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

  /// Draws the `casters` a list holds of the kinds asked for.
  pub(crate) fn record_some(
    &self,
    context: &mut RasterContext<'_>,
    draw: StaticLayoutBindings<'_>,
    args: &wgpu::Buffer,
    casters: ShadowCasters,
  ) {
    self.record_casters(context, draw, IndirectArgs::of(args), casters);
  }

  /// Clears one region of the map the pass draws into (a light face's tile, a band of a cascade), or restores it from
  /// the static atlas where `restore` is given, and draws the `casters` its list holds into it, the rest of the map
  /// kept: its arguments start at their offset.
  pub(crate) fn record_tile(
    &self,
    context: &mut RasterContext<'_>,
    region: [u32; 4],
    restore: Option<&ShadowTileRestoreParameters>,
    draw: StaticLayoutBindings<'_>,
    args: IndirectArgs<'_>,
    casters: ShadowCasters,
  ) {
    Self::set_region(context, region);

    match restore {
      Some(restore) => {
        context.get_pass().set_pipeline(&self.pipelines.writers[0]);
        context.bind(restore);
      }
      None => context.get_pass().set_pipeline(&self.pipelines.clear),
    }

    context.get_pass().draw(0..3, 0..1);
    self.record_casters(context, draw, args, casters);
  }

  /// Shifts the whole of a top-down map that moved from its copy, each texel taking its old self's depth where the map
  /// covered it before.
  pub(crate) fn record_shift(&self, context: &mut RasterContext<'_>, shift: &ToroidalScrollParameters) {
    context.get_pass().set_pipeline(&self.pipelines.writers[1]);
    context.bind(shift);
    context.get_pass().draw(0..3, 0..1);
  }

  /// Draws the `casters` a list holds into a region of the map the pass draws into, the rest of it kept.
  pub(crate) fn record_region(
    &self,
    context: &mut RasterContext<'_>,
    region: [u32; 4],
    draw: StaticLayoutBindings<'_>,
    args: &wgpu::Buffer,
    casters: ShadowCasters,
  ) {
    Self::set_region(context, region);
    self.record_casters(context, draw, IndirectArgs::of(args), casters);
  }

  /// Draws the `casters` a list holds of the kinds asked for, each batch's arguments from the offset `args` start at.
  fn record_casters(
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

    for (batch, pipeline) in StaticBatch::list_deferred().zip(&self.pipelines.batches) {
      if !casters.has(batch.layout) {
        continue;
      }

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
    writer_layouts: &[wgpu::BindGroupLayout; 2],
  ) -> XrfResult<StaticShadowPipelines> {
    let batches: Vec<wgpu::RenderPipeline> = StaticBatch::list_deferred()
      .map(|batch| {
        let description: RenderPipelineDescription = RenderPipelineDescription::new(
          "static shadow",
          StaticDrawPermutation::MODULE,
          batch.layout.get_vertex_entry(),
        )
        .with_permutation(&SHADOW_DRAW)
        .with_bind_group_layouts(&[Some(view_layout), Some(texture_layout), Some(layout)])
        .with_depth_stencil(wgpu::DepthStencilState {
          format: SunShadowMaps::FORMAT,
          depth_write_enabled: Some(true),
          depth_compare: Some(wgpu::CompareFunction::Greater),
          stencil: Default::default(),
          bias: Default::default(),
        });

        // An opaque caster writes depth alone; a cut-out one is cut first.
        source.get_render_pipeline(&if batch.class == StaticClass::CutOut {
          description.with_fragment("fs_shadow_cut_out")
        } else {
          description
        })
      })
      .collect::<XrfResult<_>>()?;
    let clear: wgpu::RenderPipeline = source.get_render_pipeline(
      &RenderPipelineDescription::new("shadow tile clear", "common/fullscreen", "vs_fullscreen")
        .with_depth_stencil(Self::get_overwritten_depth()),
    )?;

    let writers: [wgpu::RenderPipeline; 2] = [
      Self::create_depth_writer(
        source,
        "frame/shadow_tile_restore",
        "shadow tile restore",
        "vs_fullscreen",
        "fs_restore",
        &writer_layouts[0],
      )?,
      Self::create_depth_writer(
        source,
        "frame/toroidal_scroll",
        "toroidal scroll",
        "vs_fullscreen",
        "fs_shift",
        &writer_layouts[1],
      )?,
    ];

    Ok(StaticShadowPipelines {
      batches,
      clear,
      writers,
    })
  }

  /// Draws into a region of the map a pass draws into alone: its texels across and down, its width and its height.
  pub(crate) fn set_region(context: &mut RasterContext<'_>, [x, y, width, height]: [u32; 4]) {
    let pass: &mut wgpu::RenderPass<'static> = context.get_pass();

    pass.set_viewport(x as f32, y as f32, width as f32, height as f32, 0.0, 1.0);
    pass.set_scissor_rect(x, y, width, height);
  }

  /// A pipeline writing a shadow map's depth over its viewport from what its bind group reads, whatever stood there.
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

  /// A shadow map's depth written over whatever stood there.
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

/// The shadow pass's pipelines.
struct StaticShadowPipelines {
  /// One a batch, by its index.
  batches: Vec<wgpu::RenderPipeline>,
  /// Clears a tile of an atlas to the far plane, leaving the rest of it.
  clear: wgpu::RenderPipeline,
  /// Restores a tile of the light atlas from the static atlas, leaving the rest of it; and shifts a top-down map that
  /// moved, from its copy.
  writers: [wgpu::RenderPipeline; 2],
}
