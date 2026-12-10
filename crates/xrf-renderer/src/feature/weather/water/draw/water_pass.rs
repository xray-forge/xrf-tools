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

/// Draws a viewport's visible water over its lit scene, tested against the G-buffer's depth without writing it, the
/// distortion each surface causes into the distortion target while the water distorts, and its motion over what lies
/// under it. Only the water nearest along each pixel draws: a depth pass writes it first, as the engine's water, drawn
/// in its index order, lets a fold of its surface draw over a nearer one. The refractive water reads the scene as it
/// stood before the water, which it refracts, and while it reflects draws its reflection first, accumulated over the
/// frames before and blurred.
pub(crate) struct WaterPass {
  layouts: WaterLayouts,
  /// What every batch draws with, its own static draws' group bound before it.
  pipelines: PipelineSet<WaterPipelines>,
  /// The arguments the refractive water's depth pass marks where any of it shows, which its copy and blur draw by.
  indirect: WaterIndirectPass,
  blur: WaterBlurPass,
  maps: RefractiveWaterMaps,
  /// What a binding a pass does not read is given: a texel of nothing, and a ray record of nothing.
  nothing: wgpu::TextureView,
  no_rays: WaterRays,
}

impl WaterPass {
  /// The pass reducing the frame's depth into the pyramid the reflection's rays walk over.
  pub(crate) const PYRAMID_PASS: &'static str = "water pyramid";

  /// # Errors
  ///
  /// Returns an error when the shader does not compose or compile.
  pub(crate) fn new(
    queue: &wgpu::Queue,
    source: PipelineSource<'_>,
    shared_layouts: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;
    let layouts: WaterLayouts = WaterLayouts::new(device, shared_layouts);
    let nothing: wgpu::TextureView = device
      .create_texture(&wgpu::TextureDescriptor {
        label: Some("water nothing"),
        size: wgpu::Extent3d {
          width: 1,
          height: 1,
          depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: ViewTargets::SCENE,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
      })
      .create_view(&Default::default());

    Ok(Self {
      pipelines: PipelineSet::new(source.cache, WaterPipelines::new(source, &layouts)?),
      indirect: WaterIndirectPass::new(source)?,
      blur: WaterBlurPass::new(source)?,
      maps: RefractiveWaterMaps::new(device, queue, &nothing),
      nothing,
      no_rays: WaterRays::new(device, "water nothing", 0),
      layouts,
    })
  }

  /// Draws the water a view's list holds into the depth the pass draws into, its waves lifted as the frame's: a
  /// top-down map's view, its own lists and arguments.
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

  /// The bundled maps, which the puddled rain's puddles and ripples read too.
  pub(crate) fn get_maps(&self) -> &RefractiveWaterMaps {
    &self.maps
  }

  /// Makes its pipelines again where the shader library was reloaded since (`PipelineSet::refresh`), keeping
  /// the last ones where a reload is refused.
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

  /// Declares the frame's water: the nearest surface's depth, then the engine's surface, or the refractive water's
  /// scene copy, reflection and blur and its surface. Answers the G-buffer's depth with the nearest water's over it,
  /// which the resolve reprojects the water's pixels by.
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

    // Reversed, so the nearest water is the greatest; over the G-buffer's, where water behind it stays unwritten.
    let depth_pass = graph
      .add_raster_pass("water depth")
      .depth(GraphDepthAttachment::new(frame.nearest, wgpu::LoadOp::Load));

    match frame.drawn {
      // The refractive water's also marks whether any of it shows, which what is drawn about its surface draws by.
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

      self.add_batch_pass(Self::begin_surface_pass(graph, &draw), parameters, &frame, |it| {
        &it.engine
      });
    }

    frame.nearest
  }

  /// Begins the surface's pass: over the scene, the distortion target and the motion, against the read-only depth it
  /// also samples.
  fn begin_surface_pass<'g, 'a>(graph: &'g mut FrameGraph<'a>, draw: &WaterDraw<'a>) -> RasterPassBuilder<'g, 'a> {
    graph
      .add_raster_pass("water")
      .color(GraphColorAttachment::new(draw.targets.scene, wgpu::LoadOp::Load))
      .color(GraphColorAttachment::new(draw.targets.distortion, wgpu::LoadOp::Load))
      .color(GraphColorAttachment::new(draw.targets.motion, wgpu::LoadOp::Load))
      .depth(GraphDepthAttachment::new_read_only(draw.targets.depth))
  }

  /// Adds a pass drawing every water batch of the `frame` from the cull's argument buffers, with its parameters bound
  /// and the pipeline `pick` chooses.
  fn add_batch_pass<'a, P: PassParameters + Send + 'a>(
    &'a self,
    builder: RasterPassBuilder<'_, 'a>,
    parameters: P,
    frame: &WaterFrameHandles<'a>,
    pick: impl Fn(&WaterPipelines) -> &wgpu::RenderPipeline + Send + 'a,
  ) {
    self.add_listing_batch_pass(builder, parameters, None, frame, pick);
  }

  /// Adds a batch pass (`add_batch_pass`) that also leaves rays in the request list `listed` gives.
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

  /// Draws every water batch each argument buffer lists with the pipeline `pick` chooses, the pass's own group bound.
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
