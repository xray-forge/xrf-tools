use xrf_error::XrfResult;
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphColorAttachment, GraphDepthAttachment, GraphRuntime, GraphTexture,
  GraphTextureDescriptor, PassParameters, PipelineSet, RasterContext, RasterPassBuilder, StorageArrayMut,
};

use crate::feature::scene::statics::draw::static_draw_args::StaticDrawArgs;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::tracing::scene_trace::requests::trace_request_parameters::TraceRequestParameters;
use crate::feature::tracing::scene_trace::requests::water_rays::WaterRays;
use crate::feature::weather::water::draw::water_depth_drawn_parameters::WaterDepthDrawnParameters;
use crate::feature::weather::water::draw::water_depth_parameters::WaterDepthParameters;
use crate::feature::weather::water::draw::water_draw::WaterDraw;
use crate::feature::weather::water::draw::water_frame_handles::WaterFrameHandles;
use crate::feature::weather::water::draw::water_groups::WaterGroups;
use crate::feature::weather::water::draw::water_layouts::WaterLayouts;
use crate::feature::weather::water::draw::water_pipelines::WaterPipelines;
use crate::feature::weather::water::draw::water_surface_parameters::WaterSurfaceParameters;
use crate::feature::weather::water::indirect::water_indirect_pass::WaterIndirectPass;
use crate::feature::weather::water::reflection::water_blur_pass::WaterBlurPass;
use crate::feature::weather::water::refractive::refractive_water_maps::RefractiveWaterMaps;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
mod water_pass_reflection;
mod water_pass_refractive;

/// Draws the visible water of a view over its lit scene, with its distortion and motion.
///
/// A depth pass first finds the water nearest at each pixel, and only that surface is drawn: the engine's water, drawn
/// in index order, lets a fold of its surface cover a nearer one. The G-buffer's depth is tested and not written. The
/// refractive water refracts a copy of the scene from before the water, and draws its reflection first, accumulated
/// over time and blurred.
pub(crate) struct WaterPass {
  layouts: WaterLayouts,
  /// Pipelines of the water batches.
  pipelines: PipelineSet<WaterPipelines>,
  /// Indirect arguments that the refractive water's depth pass sets, and the scene copy drawn by them.
  indirect: WaterIndirectPass,
  blur: WaterBlurPass,
  maps: RefractiveWaterMaps,
  /// Empty ray records, bound by the reflection's resolve.
  no_rays: WaterRays,
}

impl WaterPass {
  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    queue: &wgpu::Queue,
    source: PipelineSource<'_>,
    shared_layouts: [&wgpu::BindGroupLayout; 3],
    nothing: &wgpu::TextureView,
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;
    let layouts: WaterLayouts = WaterLayouts::new(device, shared_layouts);

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, WaterPipelines::new(source, &layouts)?),
      indirect: WaterIndirectPass::new(source)?,
      blur: WaterBlurPass::new(source)?,
      maps: RefractiveWaterMaps::new(device, queue, nothing),
      no_rays: WaterRays::new(device, "water nothing", 0),
      layouts,
    })
  }

  /// Draws the water of a view's list, with this frame's waves, into the depth target of the pass. A top-down map uses
  /// it with its own list and arguments.
  pub(crate) fn record_depth(
    &self,
    context: &mut RasterContext<'_>,
    groups: WaterGroups<'_>,
    args: IndirectArgs<'_>,
    parameters: &WaterDepthParameters,
  ) {
    context.bind(parameters);
    self.draw_batches(context, groups, &[args], |it| &it.depth);
  }

  /// Returns the bundled maps, which the puddles and ripples of the wet surfaces also read.
  pub(crate) fn get_maps(&self) -> &RefractiveWaterMaps {
    &self.maps
  }

  /// Rebuilds the pipelines after a shader library reload (`PipelineSet::refresh`), keeping the last ones when the
  /// rebuild fails.
  pub(crate) fn refresh(&mut self, source: PipelineSource<'_>) {
    if let Err(error) = self
      .pipelines
      .refresh(source.cache, || WaterPipelines::new(source, &self.layouts))
    {
      log::error!("Water rejected, drawing with the last one: {error}");
    }

    if let Err(error) = self.indirect.refresh(source) {
      log::error!("Water scene copy rejected, copying with the last one: {error}");
    }

    if let Err(error) = self.blur.refresh(source) {
      log::error!("Water blur rejected, blurring with the last one: {error}");
    }
  }

  /// Adds the frame's water and returns the G-buffer's depth with the nearest water over it, by which the resolve
  /// reprojects the water.
  ///
  /// The passes are the depth of the nearest surface, then the engine's or the flat colour surface, or the refractive
  /// water's scene copy, reflection, blur and surface.
  pub(crate) fn add_passes<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    runtime: &mut GraphRuntime,
    draw: WaterDraw<'a>,
  ) -> GraphTexture {
    let (width, height) = draw.targets.size;
    let frame: WaterFrameHandles<'a> = WaterFrameHandles {
      uniform: runtime.push_uniform(draw.water.get_uniform()),
      skies: [
        bindings.import_view(graph, "sky cube 0", draw.skies[0]),
        bindings.import_view(graph, "sky cube 1", draw.skies[1]),
      ],
      nearest: graph.create_texture(GraphTextureDescriptor::new_2d(
        "depth with water",
        width,
        height,
        ViewTargets::DEPTH,
      )),
      args: draw.args,
      groups: WaterGroups {
        view: draw.view,
        textures: draw.textures,
        layouts: draw.layouts,
      },
      drawn: draw.water.is_refractive().then(|| self.indirect.add_args(graph)),
    };

    add_texture_copy(graph, "water depth copy", draw.targets.depth, frame.nearest);

    // The depth is reversed, so the nearest water is the greatest. Water behind the G-buffer stays unwritten.
    let depth_pass = graph
      .add_raster_pass("water depth")
      .depth(GraphDepthAttachment::new(frame.nearest, wgpu::LoadOp::Load));

    match frame.drawn {
      // The refractive water also marks whether any of it is visible, and its other passes draw by that.
      Some(drawn) => self.add_batch_pass(
        depth_pass,
        WaterDepthDrawnParameters {
          water: frame.uniform,
          depth_target: draw.targets.depth,
          water_drawn: StorageArrayMut::new(drawn.buffer),
        },
        &frame,
        |it| &it.depth_drawn,
      ),
      None => self.add_batch_pass(
        depth_pass,
        WaterDepthParameters { water: frame.uniform },
        &frame,
        |it| &it.depth,
      ),
    }

    if draw.water.is_refractive() {
      self.add_refractive_passes(graph, bindings, runtime, &draw, &frame);
    } else {
      let parameters: WaterSurfaceParameters<'a> = WaterSurfaceParameters {
        lighting: draw.lit.lighting,
        water: frame.uniform,
        depth_target: draw.targets.depth,
        sky_cube_0: frame.skies[0],
        sky_cube_1: frame.skies[1],
        sky_clamp: draw.sky_sampler,
        nearest_water: frame.nearest,
      };

      let is_flat_colored: bool = draw.water.is_flat_colored();

      self.add_batch_pass(Self::begin_surface_pass(graph, &draw), parameters, &frame, move |it| {
        if is_flat_colored { &it.flat_color } else { &it.engine }
      });
    }

    frame.nearest
  }

  /// Begins the surface pass over the scene, the distortion and the motion, with the depth read-only, as the pass also
  /// samples it.
  fn begin_surface_pass<'g, 'a>(graph: &'g mut FrameGraph<'a>, draw: &WaterDraw<'a>) -> RasterPassBuilder<'g, 'a> {
    graph
      .add_raster_pass("water")
      .color(GraphColorAttachment::new(draw.targets.scene, wgpu::LoadOp::Load))
      .color(GraphColorAttachment::new(draw.targets.distortion, wgpu::LoadOp::Load))
      .color(GraphColorAttachment::new(draw.targets.motion, wgpu::LoadOp::Load))
      .depth(GraphDepthAttachment::new_read_only(draw.targets.depth))
  }

  /// Adds a pass that draws every water batch of the `frame` from the cull's argument buffers, with the pipeline that
  /// `pick` chooses.
  fn add_batch_pass<'a, P: PassParameters + Send + 'a>(
    &'a self,
    builder: RasterPassBuilder<'_, 'a>,
    parameters: P,
    frame: &WaterFrameHandles<'a>,
    pick: impl Fn(&WaterPipelines) -> &wgpu::RenderPipeline + Send + 'a,
  ) {
    self.add_listing_batch_pass(builder, parameters, None, frame, pick);
  }

  /// Adds a batch pass (`add_batch_pass`) that also writes rays into the request list `listed`.
  fn add_listing_batch_pass<'a, P: PassParameters + Send + 'a>(
    &'a self,
    builder: RasterPassBuilder<'_, 'a>,
    parameters: P,
    listed: Option<TraceRequestParameters>,
    frame: &WaterFrameHandles<'a>,
    pick: impl Fn(&WaterPipelines) -> &wgpu::RenderPipeline + Send + 'a,
  ) {
    let args: StaticDrawArgs = frame.args;
    let groups: WaterGroups<'a> = frame.groups;
    let builder: RasterPassBuilder<'_, 'a> = match &listed {
      Some(listed) => builder.parameters(&parameters).parameters(listed),
      None => builder.parameters(&parameters),
    };

    args
      .declare(StaticDraws::declare_layouts(builder, &groups.layouts))
      .record(move |context| {
        let args: Vec<IndirectArgs<'_>> = args.resolve(context).into_iter().map(IndirectArgs::of).collect();

        context.bind(&parameters);

        if let Some(listed) = &listed {
          context.bind(listed);
        }

        self.draw_batches(context, groups, &args, pick);
      });
  }

  /// Draws every water batch of each argument buffer with the pipeline that `pick` chooses. The group of the pass is
  /// already bound.
  fn draw_batches(
    &self,
    context: &mut RasterContext<'_>,
    WaterGroups {
      view,
      textures,
      layouts,
    }: WaterGroups<'_>,
    args: &[IndirectArgs<'_>],
    pick: impl Fn(&WaterPipelines) -> &wgpu::RenderPipeline,
  ) {
    context.get_pass().set_bind_group(0, &view.bind_group, &[]);
    context.get_pass().set_bind_group(1, textures, &[]);

    context.get_pass().set_pipeline(pick(&self.pipelines));

    for batch in StaticBatch::list_water() {
      context.bind(&layouts[batch.layout.get_index()]);

      for args in args {
        context
          .get_pass()
          .draw_indirect(args.buffer, args.offset + batch.get_args_offset());
      }
    }
  }
}
