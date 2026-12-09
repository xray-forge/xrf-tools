use xrf_error::XrfResult;
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphBuffer, GraphBufferAccess, GraphColorAttachment, GraphDeclaration,
  GraphDepthAttachment, GraphRuntime, GraphTexture, GraphTextureDescriptor, PassParameters, PipelineSet, RasterContext,
  RasterPassBuilder, RenderPipelineDescription, StorageArray, StorageArrayMut, StorageValue, StorageValueMut,
  UniformBinding,
};

use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::feature::scene::statics::draw::static_draws::StaticDraws;
use crate::feature::tracing::scene_trace::reflection_scene_parameters::ReflectionSceneParameters;
use crate::feature::tracing::scene_trace::requests::trace_request_handles::TraceRequestHandles;
use crate::feature::tracing::scene_trace::requests::trace_request_parameters::TraceRequestParameters;
use crate::feature::tracing::scene_trace::requests::water_ray_parameters::WaterRayParameters;
use crate::feature::tracing::scene_trace::requests::water_rays::WaterRays;
use crate::feature::tracing::scene_trace::requests::water_rays_uniform::WaterRaysUniform;
use crate::feature::tracing::scene_trace::scene_trace_bindings::SceneTraceBindings;
use crate::feature::tracing::scene_trace::scene_trace_request::SceneTraceRequest;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::water::draw::traced_water::TracedWater;
use crate::feature::weather::water::draw::water_depth_drawn_parameters::WaterDepthDrawnParameters;
use crate::feature::weather::water::draw::water_depth_parameters::WaterDepthParameters;
use crate::feature::weather::water::draw::water_draw::WaterDraw;
use crate::feature::weather::water::draw::water_groups::WaterGroups;
use crate::feature::weather::water::draw::water_parameter_layouts::WaterParameterLayouts;
use crate::feature::weather::water::draw::water_pipelines::WaterPipelines;
use crate::feature::weather::water::draw::water_surface_parameters::WaterSurfaceParameters;
use crate::feature::weather::water::indirect::water_indirect_args::WaterIndirectArgs;
use crate::feature::weather::water::indirect::water_indirect_pass::WaterIndirectPass;
use crate::feature::weather::water::reflection::water_blur_pass::WaterBlurPass;
use crate::feature::weather::water::reflection::water_blur_uniform::WaterBlurUniform;
use crate::feature::weather::water::reflection::water_blur_way::WaterBlurWay;
use crate::feature::weather::water::reflection::water_reflected::WaterReflected;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::feature::weather::water::reflection::water_reflection_inputs::WaterReflectionInputs;
use crate::feature::weather::water::reflection::water_reflection_parameters::WaterReflectionParameters;
use crate::feature::weather::water::refractive::refractive_water_maps::RefractiveWaterMaps;
use crate::feature::weather::water::refractive::refractive_water_parameters::RefractiveWaterParameters;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;
use crate::feature::weather::water::water_feature::WaterFeature;
use crate::feature::weather::water::water_uniform::WaterUniform;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::build::indirect_args::IndirectArgs;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::scene::static_scene::draw::static_batch::StaticBatch;

/// What the frame's water passes share once declared: the uniforms, both skies, the nearest water, the cull's argument
/// buffers, the groups below the passes' own, and for the refractive water the arguments its depth pass sets where any
/// of it shows.
struct WaterFrameHandles<'a> {
  uniform: UniformBinding<WaterUniform>,
  skies: [GraphTexture; 2],
  nearest: GraphTexture,
  args: Vec<GraphBuffer>,
  groups: WaterGroups<'a>,
  drawn: Option<WaterIndirectArgs>,
}

/// Draws a viewport's visible water over its lit scene, tested against the G-buffer's depth without writing it, the
/// distortion each surface causes into the distortion target while the water distorts, and its motion over what lies
/// under it. Only the water nearest along
/// each pixel draws: a depth pass writes it first, as the engine's water, drawn in its index order, lets a fold of its
/// surface draw over a nearer one. The refractive water reads the scene as it stood before the water, which it
/// refracts, and while it reflects draws its reflection first, accumulated over the frames before and blurred.
pub(crate) struct WaterPass {
  /// The view's, the bindless textures' and the static draws' layouts, which every water pipeline binds below its own.
  layouts: [wgpu::BindGroupLayout; 3],
  /// The list the reflection leaves the rays the screen does not answer in, bound at group 3.
  request_layout: wgpu::BindGroupLayout,
  parameter_layouts: WaterParameterLayouts,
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
    [view_layout, scene_layout, texture_layout]: [&wgpu::BindGroupLayout; 3],
  ) -> XrfResult<Self> {
    let device: &wgpu::Device = source.device;

    let layouts: [wgpu::BindGroupLayout; 3] = [view_layout.clone(), texture_layout.clone(), scene_layout.clone()];
    let request_layout: wgpu::BindGroupLayout = TraceRequestParameters::create_layout(device);
    let parameter_layouts: WaterParameterLayouts = WaterParameterLayouts::new(device);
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
      pipelines: PipelineSet::new(
        source.cache,
        Self::create_pipelines(source, &layouts, &request_layout, &parameter_layouts)?,
      ),
      indirect: WaterIndirectPass::new(source)?,
      blur: WaterBlurPass::new(source)?,
      maps: RefractiveWaterMaps::new(device, queue, &nothing),
      nothing,
      no_rays: WaterRays::new(device, "water nothing", 0),
      layouts,
      request_layout,
      parameter_layouts,
    })
  }

  /// Draws the water a view's list holds into the depth the pass draws into, its waves lifted as the frame's: an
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
    if let Err(error) = self.pipelines.refresh(source.cache, || {
      Self::create_pipelines(source, &self.layouts, &self.request_layout, &self.parameter_layouts)
    }) {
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
      args: draw.args.clone(),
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
        None,
        &frame.args,
        frame.groups,
        |it| &it.depth_drawn,
      ),
      None => self.add_batch_pass(
        depth_pass,
        WaterDepthParameters { water: frame.uniform },
        None,
        &frame.args,
        frame.groups,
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

      self.add_batch_pass(
        Self::begin_surface_pass(graph, &draw),
        parameters,
        None,
        &frame.args,
        frame.groups,
        |it| &it.engine,
      );
    }

    frame.nearest
  }

  /// Declares the refractive water over the frame's copy before it, which it refracts: the copy where the resolve takes
  /// none, its reflection and the reflection's blur while it reflects, then its surface; nothing without the arguments
  /// its depth pass set.
  fn add_refractive_passes<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    runtime: &mut GraphRuntime,
    draw: &WaterDraw<'a>,
    frame: &WaterFrameHandles<'a>,
  ) {
    let water: &WaterFeature = draw.water;
    // Whether any of the water shows this frame, as its depth pass marked it: the copy and the blur below draw by it,
    // so water every nearer surface hides costs none of their work.
    let Some(args) = frame.drawn else {
      return;
    };
    // The resolve's copy where it reads one too, the water's own otherwise.
    let scene: GraphTexture = draw
      .before_water
      .unwrap_or_else(|| self.indirect.add_scene_copy(graph, draw.targets, args));
    let refractive: UniformBinding<RefractiveWaterUniform> = runtime.push_uniform(water.get_refractive_uniform());
    let mut import = |label: &'static str, view: &'a wgpu::TextureView| bindings.import_view(graph, label, view);
    let nothing: GraphTexture = import("water nothing", &self.nothing);
    let maps: [GraphTexture; 6] = [
      import("water perlin", &self.maps.perlin),
      import("water normal", &self.maps.normal),
      import("water wind", &self.maps.wind),
      import("water caustics", &self.maps.caustics),
      import("water height", &self.maps.height),
      import("water ripples", &self.maps.ripples),
    ];
    let reflection: Option<WaterReflectionInputs<'a>> =
      water.get_reflection().map(|reflection| WaterReflectionInputs {
        refractive,
        scene,
        nothing,
        reflection,
        histories: reflection
          .histories
          .get_sides()
          .map(|side| import("water reflection", &side.view)),
        args,
      });

    let WaterReflected { blurred, history } = match reflection {
      Some(inputs) => self.add_reflection_passes(GraphDeclaration::new(graph, bindings, runtime), draw, frame, inputs),
      None => WaterReflected {
        blurred: nothing,
        history: nothing,
      },
    };

    let parameters: RefractiveWaterParameters<'a> = RefractiveWaterParameters {
      lighting: draw.lit.lighting,
      water: frame.uniform,
      refractive,
      depth_target: draw.targets.depth,
      sky_cube_0: frame.skies[0],
      sky_cube_1: frame.skies[1],
      sky_clamp: draw.sky_sampler,
      nearest_water: frame.nearest,
      water_scene: scene,
      reflection_blurred: blurred,
      reflection_clear: history,
      perlin_map: maps[0],
      sun_seen: draw.sun_seen,
      wave_map: maps[1],
      wind_map: maps[2],
      caustics_map: maps[3],
      height_map: maps[4],
      ripple_map: maps[5],
      rain_rings: draw.rings,
    };

    match draw.guides.filter(|_| self.pipelines.refractive_guided.is_some()) {
      Some(guides) => self.add_batch_pass(
        Self::begin_surface_pass(graph, draw)
          .color(GraphColorAttachment::new(guides.specular_albedo, wgpu::LoadOp::Load))
          .color(GraphColorAttachment::new(guides.normals, wgpu::LoadOp::Load))
          .color(GraphColorAttachment::new(guides.hit_distance, wgpu::LoadOp::Load)),
        parameters,
        None,
        &frame.args,
        frame.groups,
        |it| it.refractive_guided.as_ref().unwrap_or(&it.refractive),
      ),
      None => self.add_batch_pass(
        Self::begin_surface_pass(graph, draw),
        parameters,
        None,
        &frame.args,
        frame.groups,
        |it| &it.refractive,
      ),
    }
  }

  /// Declares the water's reflection over the frame's copy before it (`scene`): traced on the screen into the current
  /// reflection, the rays the screen left traced against the level's geometry, resolved over time into its history and
  /// blurred. Answers the reflection blurred and the history written.
  fn add_reflection_passes<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    draw: &WaterDraw<'a>,
    frame: &WaterFrameHandles<'a>,
    inputs: WaterReflectionInputs<'a>,
  ) -> WaterReflected {
    let WaterReflectionInputs {
      refractive,
      scene,
      nothing,
      reflection,
      histories,
      args,
    } = inputs;
    let (width, height) = draw.targets.size;
    let [written, read]: [GraphTexture; 2] = histories;

    // The frame's depth as it stands now, the grass in it, reduced to its nearest for the rays to walk over.
    draw.depth_pyramid.add_passes(
      &mut *graph,
      &mut *bindings,
      Self::PYRAMID_PASS,
      (&reflection.pyramid, draw.targets.depth),
      PyramidReduction::Nearest,
    );

    let nearest_depth: GraphTexture = bindings.import_view(graph, "water nearest depth", &reflection.pyramid.view);
    let current: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "water reflection current",
      width,
      height,
      WaterReflection::CURRENT_FORMAT,
    ));
    let listed: TraceRequestHandles =
      draw
        .scene_trace
        .add_reset(graph, bindings, "water reflection requests clear", &reflection.requests);
    let rays: GraphBuffer = bindings.import_buffer(graph, "water reflection rays", &reflection.rays.records);
    let no_rays: GraphBuffer = bindings.import_buffer(graph, "water nothing rays", &self.no_rays.records);
    let seen: GraphBuffer = bindings.import_buffer(graph, "water seen", &reflection.visibility.seen);
    let parameters: WaterReflectionParameters<'a> = WaterReflectionParameters {
      lighting: draw.lit.lighting,
      water: frame.uniform,
      refractive,
      depth_target: draw.targets.depth,
      sky_cube_0: frame.skies[0],
      sky_cube_1: frame.skies[1],
      sky_clamp: draw.sky_sampler,
      nearest_water: frame.nearest,
      water_scene: scene,
      reflection_history: read,
      nearest_depth,
      material_target: draw.targets.material,
      water_current: nothing,
      water_rays: StorageArrayMut::new(rays),
      water_seen: StorageValueMut::new(seen),
    };

    self.add_batch_pass(
      graph
        .add_raster_pass("water reflection")
        .color(GraphColorAttachment::new(
          current,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .depth(GraphDepthAttachment::new_read_only(draw.targets.depth)),
      parameters,
      Some(listed.to_listed()),
      &frame.args,
      frame.groups,
      |it| &it.reflection,
    );

    // The rays the screen left, from the list or every pixel's records, traced into the reflection.
    if let Some(TracedWater {
      sky,
      scene: TracedScene { trace, textures },
    }) = draw.traced
    {
      let no_ends: GraphTexture = bindings.import_view(graph, "scene trace no ends", draw.scene_trace.get_no_ends());
      let scene_bindings: SceneTraceBindings<'a> = SceneTraceBindings {
        view: draw.view,
        parameters: ReflectionSceneParameters {
          lighting: draw.lit.lighting,
          material_lut: draw.lit.material_lut,
          lut_sampler: draw.lit.lut_sampler,
          exposure: StorageValue::new(draw.lit.exposure),
          traced_out: current,
          ends_out: no_ends,
          screen_scene: scene,
          screen_depth: draw.targets.depth,
        },
        sky,
        trace,
        textures,
      };

      if draw.water.is_fully_traced() {
        let refractive_values: &RefractiveWaterUniform = draw.water.get_refractive_uniform();
        let water_rays: WaterRayParameters = WaterRayParameters {
          water_rays: StorageArray::new(rays),
          water_rays_frame: runtime.push_uniform(&WaterRaysUniform {
            trace_distance: refractive_values.trace_distance,
            sky_share: draw.water.get_uniform().reflection,
            frame: refractive_values.trace_frame,
          }),
          water_depth: frame.nearest,
          water_calibration: StorageArrayMut::new(bindings.import_buffer(
            graph,
            "water reflection calibration",
            &reflection.rays.calibration,
          )),
        };

        draw
          .scene_trace
          .add_trace_pixels(graph, "water scene", draw.targets.size, scene_bindings, water_rays);
      } else {
        draw.scene_trace.add_trace(
          graph,
          SceneTraceRequest {
            dispatch_label: "water scene dispatch",
            trace_label: "water scene",
            handles: listed,
          },
          scene_bindings,
        );
      }
    }

    self.add_batch_pass(
      graph
        .add_raster_pass("water reflection resolve")
        .color(GraphColorAttachment::new(
          written,
          // Transparent where no water draws, so the next frame keeps no history there.
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .depth(GraphDepthAttachment::new_read_only(draw.targets.depth)),
      WaterReflectionParameters {
        water_current: current,
        water_rays: StorageArrayMut::new(no_rays),
        ..parameters
      },
      None,
      &frame.args,
      frame.groups,
      |it| &it.reflection_resolve,
    );
    // Whether any of the water showed, read back a frame or more late, which every pixel's trace waits for.
    reflection.visibility.add_readback(graph, seen);

    // Blurred only about the tiles the water may touch: down within them, across within the rows down reads.
    let half: (u32, u32) = (width.div_ceil(2), height.div_ceil(2));
    let tiles: &ScreenTiles = draw.water.get_tiles();
    let reach: u32 = (WaterBlurUniform::REACH * ScreenTiles::ROWS).div_ceil(half.1);
    let across: GraphTexture = self.blur.add(
      graph,
      runtime,
      WaterBlurWay {
        name: "water blur across",
        source: written,
        size: half,
        way: WaterBlurUniform::ACROSS,
        rects: tiles.grown(0, reach).get_rects(half),
        args,
      },
      refractive,
    );
    let down: GraphTexture = self.blur.add(
      graph,
      runtime,
      WaterBlurWay {
        name: "water blur down",
        source: across,
        size: half,
        way: WaterBlurUniform::DOWN,
        rects: tiles.get_rects(half),
        args,
      },
      refractive,
    );

    WaterReflected {
      blurred: down,
      history: written,
    }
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

  /// Adds a pass drawing every water batch from the cull's argument buffers, with its parameters bound, the request
  /// list its rays are left in where `listed` gives one, and the pipeline `pick` chooses.
  fn add_batch_pass<'a, P: PassParameters + Send + 'a>(
    &'a self,
    builder: RasterPassBuilder<'_, 'a>,
    parameters: P,
    listed: Option<TraceRequestParameters>,
    args: &[GraphBuffer],
    groups: WaterGroups<'a>,
    pick: impl Fn(&WaterPipelines) -> &wgpu::RenderPipeline + Send + 'a,
  ) {
    let args: Vec<GraphBuffer> = args.to_vec();
    let builder: RasterPassBuilder<'_, 'a> = match &listed {
      Some(listed) => builder.parameters(&parameters).parameters(listed),
      None => builder.parameters(&parameters),
    };

    args
      .iter()
      .fold(
        StaticDraws::declare_layouts(builder, &groups.layouts),
        |builder, args| builder.buffer(*args, GraphBufferAccess::Indirect),
      )
      .record(move |context| {
        let args: Vec<IndirectArgs<'_>> = args
          .iter()
          .map(|args| IndirectArgs::of(context.get_buffer(*args)))
          .collect();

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

  /// The pipelines every batch draws with: the depth, alone or marking whether the water shows, and the engine's
  /// surface from `static/water`, the refractive surface from `static/water_refractive`, each module with its own group
  /// 3; its reflection and resolve from `static/water_reflection`, with its own group 4 past the request list the
  /// reflection fills.
  fn create_pipelines(
    source: PipelineSource<'_>,
    [view_layout, texture_layout, scene_layout]: &[wgpu::BindGroupLayout; 3],
    request_layout: &wgpu::BindGroupLayout,
    parameters: &WaterParameterLayouts,
  ) -> XrfResult<WaterPipelines> {
    let engine_layouts: [Option<&wgpu::BindGroupLayout>; 4] = [
      Some(view_layout),
      Some(texture_layout),
      Some(scene_layout),
      Some(&parameters.engine),
    ];
    let refractive_layouts: [Option<&wgpu::BindGroupLayout>; 4] = [
      Some(view_layout),
      Some(texture_layout),
      Some(scene_layout),
      Some(&parameters.refractive),
    ];
    let depth_layouts: [Option<&wgpu::BindGroupLayout>; 4] = [
      Some(view_layout),
      Some(texture_layout),
      Some(scene_layout),
      Some(&parameters.depth),
    ];
    let depth_drawn_layouts: [Option<&wgpu::BindGroupLayout>; 4] = [
      Some(view_layout),
      Some(texture_layout),
      Some(scene_layout),
      Some(&parameters.depth_drawn),
    ];
    let reflection_layouts: [Option<&wgpu::BindGroupLayout>; 5] = [
      Some(view_layout),
      Some(texture_layout),
      Some(scene_layout),
      Some(request_layout),
      Some(&parameters.reflection),
    ];
    let resolve_layouts: [Option<&wgpu::BindGroupLayout>; 5] = [
      Some(view_layout),
      Some(texture_layout),
      Some(scene_layout),
      None,
      Some(&parameters.reflection),
    ];
    let blended = |format: wgpu::TextureFormat| {
      Some(wgpu::ColorTargetState {
        format,
        blend: Some(wgpu::BlendState::ALPHA_BLENDING),
        write_mask: wgpu::ColorWrites::ALL,
      })
    };
    // The surface's motion replaces what lies under it, which the resolve would carry the water's pixels by otherwise.
    let targets: [Option<wgpu::ColorTargetState>; 3] = [
      blended(ViewTargets::SCENE),
      blended(ViewTargets::DISTORTION),
      Some(ViewTargets::MOTION.into()),
    ];
    // Ray reconstruction's guides past them, replaced where the refractive water draws.
    let guided_targets: Vec<Option<wgpu::ColorTargetState>> = targets
      .iter()
      .cloned()
      .chain(WaterPipelines::GUIDES.map(|format| Some(format.into())))
      .collect();
    let reflection_targets: [Option<wgpu::ColorTargetState>; 1] = [Some(WaterReflection::FORMAT.into())];
    let current_targets: [Option<wgpu::ColorTargetState>; 1] = [Some(WaterReflection::CURRENT_FORMAT.into())];
    let describe = |label: &'static str,
                    module: &'static str,
                    bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
                    is_written: bool|
     -> RenderPipelineDescription {
      RenderPipelineDescription::new(label, module, "vs_water")
        .with_bind_group_layouts(bind_group_layouts)
        .with_primitive(wgpu::PrimitiveState {
          front_face: wgpu::FrontFace::Ccw,
          cull_mode: Some(wgpu::Face::Back),
          ..Default::default()
        })
        .with_depth_stencil(wgpu::DepthStencilState {
          format: ViewTargets::DEPTH,
          depth_write_enabled: Some(is_written),
          depth_compare: Some(wgpu::CompareFunction::Greater),
          stencil: Default::default(),
          bias: Default::default(),
        })
    };
    let surface = |(label, module, entry): (&'static str, &'static str, &'static str),
                   bind_group_layouts: &[Option<&wgpu::BindGroupLayout>],
                   targets: &[Option<wgpu::ColorTargetState>]|
     -> XrfResult<wgpu::RenderPipeline> {
      source.get_render_pipeline(
        &describe(label, module, bind_group_layouts, false)
          .with_fragment(entry)
          .with_targets(targets.to_vec()),
      )
    };

    Ok(WaterPipelines {
      depth: source.get_render_pipeline(&describe("water depth", "static/water", &depth_layouts, true))?,
      depth_drawn: source.get_render_pipeline(
        &describe("water depth drawn", "static/water", &depth_drawn_layouts, true)
          .with_fragment("fs_water_depth_drawn"),
      )?,
      reflection: surface(
        ("water reflection", "static/water_reflection", "fs_water_reflection"),
        &reflection_layouts,
        &current_targets,
      )?,
      reflection_resolve: surface(
        (
          "water reflection resolve",
          "static/water_reflection",
          "fs_water_resolve",
        ),
        &resolve_layouts,
        &reflection_targets,
      )?,
      engine: surface(("water", "static/water", "fs_water"), &engine_layouts, &targets)?,
      refractive: surface(
        ("water refractive", "static/water_refractive", "fs_water_refractive"),
        &refractive_layouts,
        &targets,
      )?,
      refractive_guided: (source.device.limits().max_color_attachment_bytes_per_sample >= WaterPipelines::GUIDED_BYTES)
        .then(|| {
          surface(
            (
              "water refractive guided",
              "static/water_refractive",
              "fs_water_refractive_guided",
            ),
            &refractive_layouts,
            &guided_targets,
          )
        })
        .transpose()?,
    })
  }
}
