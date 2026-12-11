use xrf_error::XrfResult;
use xrf_renderer_core::{PassParameters, PipelineSet, RasterContext};

use crate::feature::page::pick_glass::PickGlass;
use crate::feature::scene::statics::draw::static_draw_bindings::StaticDrawBindings;
use crate::feature::scene::statics::draw::static_draw_parameters::StaticDrawParameters;
use crate::feature::scene::statics::draw::static_impostor_parameters::StaticImpostorParameters;
use crate::feature::scene::statics::draw::static_mark_draw::StaticMarkDraw;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_frame_pipelines::GBufferFramePipelines;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_impostor_pipelines::GBufferImpostorPipelines;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_layouts::GBufferLayouts;
use crate::feature::scene::statics::gbuffer::pipelines::gbuffer_pipelines::GBufferPipelines;
use crate::feature::scene::statics::gbuffer::static_gbuffer_draw::{StaticGBufferDraw, StaticGBufferPart};
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_cull_scratch::StaticCullScratch;

/// Draws the static scene into a viewport's G-buffer: the cut-out batches' depth alone first, and the opaque ones' too
/// where the frame asks for a depth pass, then one indirect draw a batch, its visible clusters as instances, a batch
/// whose depth was drawn shaded only where its depth is the one drawn, then one for the impostors standing in for
/// distant trees. A frame inspecting its surfaces (a wireframe, the asset checker, alpha
/// hidden, a surface debug view) draws with pipelines keeping their code; any other with pipelines without it. For the
/// overdraw's debug view it draws every batch again, counting each surface drawn over a pixel; for the quad overdraw's,
/// the deferred batches again over the depth, naming the triangle each pixel shades; for the helpers, the
/// spawned models' batches again where they were drawn, marking the models a view's helpers mark.
pub(crate) struct StaticGBufferPass {
  layout: wgpu::BindGroupLayout,
  impostor_layout: wgpu::BindGroupLayout,
  view_layout: wgpu::BindGroupLayout,
  texture_layout: wgpu::BindGroupLayout,
  /// The marked models' places and colours, which a view's helpers bind (`HelpersFeature::get_marks`).
  marks_layout: wgpu::BindGroupLayout,
  pipelines: PipelineSet<GBufferPipelines>,
  impostor_pipelines: PipelineSet<GBufferImpostorPipelines>,
}

impl StaticGBufferPass {
  pub(crate) fn new(
    source: PipelineSource<'_>,
    view_layout: &wgpu::BindGroupLayout,
    texture_layout: &wgpu::BindGroupLayout,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layout: wgpu::BindGroupLayout = StaticDrawParameters::create_layout(device);
    let impostor_layout: wgpu::BindGroupLayout = StaticImpostorParameters::create_layout(device);
    let marks_layout: wgpu::BindGroupLayout = Self::create_marks_layout(device);
    let pipelines: GBufferPipelines = GBufferPipelines::create(
      source,
      GBufferLayouts {
        view: view_layout,
        draw: &layout,
        texture: texture_layout,
        marks: &marks_layout,
      },
    )?;
    let impostor_pipelines: GBufferImpostorPipelines =
      GBufferImpostorPipelines::create(source, [view_layout, texture_layout, &impostor_layout])?;

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, pipelines),
      impostor_pipelines: PipelineSet::new(source.cache, impostor_pipelines),
      impostor_layout,
      view_layout: view_layout.clone(),
      texture_layout: texture_layout.clone(),
      marks_layout,
      layout,
    })
  }

  /// What the helper marks pass binds as its fourth group: the marked models' places and colours, by place ascending.
  fn create_marks_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
      label: Some("helper marks"),
      entries: &[wgpu::BindGroupLayoutEntry {
        binding: 0,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Buffer {
          ty: wgpu::BufferBindingType::Storage { read_only: true },
          has_dynamic_offset: false,
          min_binding_size: None,
        },
        count: None,
      }],
    })
  }

  /// The layout a view's helpers bind their marked models by.
  pub(crate) fn get_marks_layout(&self) -> &wgpu::BindGroupLayout {
    &self.marks_layout
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    let drawn: XrfResult = self.pipelines.refresh(source.cache, || {
      GBufferPipelines::create(
        source,
        GBufferLayouts {
          view: &self.view_layout,
          draw: &self.layout,
          texture: &self.texture_layout,
          marks: &self.marks_layout,
        },
      )
    });
    let impostors: XrfResult = self.impostor_pipelines.refresh(source.cache, || {
      GBufferImpostorPipelines::create(source, [&self.view_layout, &self.texture_layout, &self.impostor_layout])
    });

    if let Err(error) = drawn.and(impostors) {
      log::error!("Static G-buffer rejected, drawing with the last one: {error}");
    }
  }

  /// Draws the visible clusters an argument buffer lists into the pass's G-buffer, for the part `draw` names
  /// (`StaticGBufferPart`).
  pub(crate) fn record(
    &self,
    context: &mut RasterContext<'_>,
    StaticDrawBindings { view, draws, textures }: StaticDrawBindings<'_>,
    IndirectArgs { buffer: args, offset }: IndirectArgs<'_>,
    draw: StaticGBufferDraw,
  ) {
    let StaticGBufferDraw {
      is_inspected,
      is_prepassed,
      part,
    } = draw;
    let drawing: &GBufferFramePipelines = if is_inspected {
      &self.pipelines.inspected
    } else {
      &self.pipelines.plain
    };

    context.get_pass().set_bind_group(0, &view.bind_group, &[]);
    context.get_pass().set_bind_group(1, textures, &[]);

    match part {
      StaticGBufferPart::Depth => {
        for (batch, prepass) in StaticBatch::list_deferred().zip(&drawing.prepasses) {
          if batch.class == StaticClass::CutOut || is_prepassed {
            context.bind(&draws.layouts[batch.layout.get_index()]);
            context.get_pass().set_pipeline(prepass);
            context.get_pass().draw_indirect(args, offset + batch.get_args_offset());
          }
        }
      }
      StaticGBufferPart::Shading => {
        let shading: &[wgpu::RenderPipeline] = if is_prepassed {
          &drawing.prepassed_draws
        } else {
          &drawing.draws
        };

        for (batch, pipeline) in StaticBatch::list_deferred().zip(shading) {
          context.bind(&draws.layouts[batch.layout.get_index()]);
          context.get_pass().set_pipeline(pipeline);
          context.get_pass().draw_indirect(args, offset + batch.get_args_offset());
        }
      }
      StaticGBufferPart::Impostors => {
        context.bind(&draws.impostors);
        context.get_pass().set_pipeline(&self.impostor_pipelines.draw);
        context
          .get_pass()
          .draw_indirect(args, offset + StaticCullScratch::IMPOSTOR_ARGS_OFFSET);
      }
    }
  }

  /// Draws the frame's visible clusters again into a pick's one texel, through a camera narrowed to it, in the render
  /// pass the graph opened on the pick's target: the translucent ones too, glass the nearest a click meets, unless the
  /// pick passes them by.
  pub(crate) fn pick(
    &self,
    context: &mut RasterContext<'_>,
    StaticDrawBindings { view, draws, textures }: StaticDrawBindings<'_>,
    args: &[&wgpu::Buffer],
    glass: PickGlass,
  ) {
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);
    context.get_pass().set_bind_group(1, textures, &[]);

    let translucency: &[wgpu::RenderPipeline] = match glass {
      PickGlass::PassesBy => &[],
      PickGlass::Meets => &self.pipelines.translucent_picks,
    };
    let deferred = StaticBatch::list_deferred().zip(&self.pipelines.picks);

    for (batch, pipeline) in deferred.chain(GBufferPipelines::list_translucent_picks().zip(translucency)) {
      context.bind(&draws.layouts[batch.layout.get_index()]);
      context.get_pass().set_pipeline(pipeline);

      for args in args {
        context.get_pass().draw_indirect(args, batch.get_args_offset());
      }
    }

    if let Some(args) = args.first() {
      context.bind(&draws.impostors);
      context.get_pass().set_pipeline(&self.impostor_pipelines.pick);
      context
        .get_pass()
        .draw_indirect(args, StaticCullScratch::IMPOSTOR_ARGS_OFFSET);
    }
  }

  /// Whether the device names the triangle a fragment shades, which the quad overdraw's view draws by.
  pub(crate) fn can_identify_triangles(&self) -> bool {
    !self.pipelines.triangle_ids.is_empty()
  }

  /// Draws the deferred batches of the clusters the argument buffers list again into the triangle ids the graph opened,
  /// over the view's depth: each pixel the triangle shading it in the G-buffer.
  pub(crate) fn record_triangle_ids(
    &self,
    context: &mut RasterContext<'_>,
    StaticDrawBindings { view, draws, textures }: StaticDrawBindings<'_>,
    args: &[&wgpu::Buffer],
  ) {
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);
    context.get_pass().set_bind_group(1, textures, &[]);

    for (batch, pipeline) in StaticBatch::list_deferred().zip(&self.pipelines.triangle_ids) {
      context.bind(&draws.layouts[batch.layout.get_index()]);
      context.get_pass().set_pipeline(pipeline);

      for args in args {
        context.get_pass().draw_indirect(args, batch.get_args_offset());
      }
    }
  }

  /// Draws every batch of the clusters the argument buffers list again into the target the graph opened, with no depth
  /// test, each fragment adding one: how many of the static scene's surfaces were drawn over each pixel, hidden or not.
  pub(crate) fn record_overdraw(
    &self,
    context: &mut RasterContext<'_>,
    StaticDrawBindings { view, draws, textures }: StaticDrawBindings<'_>,
    args: &[&wgpu::Buffer],
  ) {
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);
    context.get_pass().set_bind_group(1, textures, &[]);

    for (batch, pipeline) in StaticBatch::list().zip(&self.pipelines.overdraws) {
      context.bind(&draws.layouts[batch.layout.get_index()]);
      context.get_pass().set_pipeline(pipeline);

      for args in args {
        context.get_pass().draw_indirect(args, batch.get_args_offset());
      }
    }
  }

  /// Draws the spawned models' batches of the clusters the argument buffers list again into the marks target the graph
  /// opened, over the view's depth, each fragment where its model drew the depth kept: the colour its helper marks it
  /// in (`marks`), nothing for an unmarked one.
  pub(crate) fn mark(&self, context: &mut RasterContext<'_>, draw: StaticMarkDraw<'_>) {
    context.get_pass().set_bind_group(0, &draw.view.bind_group, &[]);
    context.get_pass().set_bind_group(1, draw.textures, &[]);
    context.get_pass().set_bind_group(3, draw.marks, &[]);

    for (batch, pipeline) in GBufferPipelines::list_marked().zip(&self.pipelines.marks) {
      context.bind(&draw.draws.layouts[batch.layout.get_index()]);
      context.get_pass().set_pipeline(pipeline);

      for args in draw.args {
        context.get_pass().draw_indirect(args, batch.get_args_offset());
      }
    }
  }
}
