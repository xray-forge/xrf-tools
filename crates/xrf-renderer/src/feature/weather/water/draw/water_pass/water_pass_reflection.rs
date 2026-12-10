use xrf_renderer_core::{
  FrameGraph, GraphBuffer, GraphColorAttachment, GraphDeclaration, GraphDepthAttachment, GraphRuntime, GraphTexture,
  GraphTextureDescriptor, StorageArray, StorageArrayMut, StorageValue, StorageValueMut,
};

use crate::feature::scene::pyramid::pyramid_reduction::PyramidReduction;
use crate::feature::tracing::scene_trace::reflection_scene_parameters::ReflectionSceneParameters;
use crate::feature::tracing::scene_trace::requests::trace_request_handles::TraceRequestHandles;
use crate::feature::tracing::scene_trace::requests::water_ray_parameters::WaterRayParameters;
use crate::feature::tracing::scene_trace::requests::water_rays_uniform::WaterRaysUniform;
use crate::feature::tracing::scene_trace::scene_trace_bindings::SceneTraceBindings;
use crate::feature::tracing::scene_trace::scene_trace_request::SceneTraceRequest;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::weather::water::draw::traced_water::TracedWater;
use crate::feature::weather::water::draw::water_draw::WaterDraw;
use crate::feature::weather::water::draw::water_frame_handles::WaterFrameHandles;
use crate::feature::weather::water::draw::water_pass::WaterPass;
use crate::feature::weather::water::reflection::water_blur_uniform::WaterBlurUniform;
use crate::feature::weather::water::reflection::water_blur_way::WaterBlurWay;
use crate::feature::weather::water::reflection::water_reflected::WaterReflected;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::feature::weather::water::reflection::water_reflection_inputs::WaterReflectionInputs;
use crate::feature::weather::water::reflection::water_reflection_parameters::WaterReflectionParameters;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;
use crate::frame::targets::depth_pyramid::DepthPyramid;
use crate::frame::targets::screen_tiles::ScreenTiles;

impl WaterPass {
  /// Declares the water's reflection over the frame's copy before it (`scene`): traced on the screen into the current
  /// reflection, the rays the screen left traced against the level's geometry, resolved over time into its history and
  /// blurred. Answers the reflection blurred and the history written.
  pub(super) fn add_reflection_passes<'a>(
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
      reflection,
      written,
      read,
      args: _,
    } = inputs;
    let (width, height) = draw.targets.size;

    // The frame's depth as it stands now, the grass in it, reduced to its nearest for the rays to walk over: the
    // screen-space reflections' where it holds that depth at this size, its own reduced again otherwise.
    let pyramid: &'a DepthPyramid = match draw
      .reflections_pyramid
      .filter(|it| (it.width, it.height) == (reflection.pyramid.width, reflection.pyramid.height))
    {
      Some(shared) => shared,
      None => {
        draw.depth_pyramid.add_passes(
          &mut *graph,
          &mut *bindings,
          Self::PYRAMID_PASS,
          (&reflection.pyramid, draw.targets.depth),
          PyramidReduction::Nearest,
        );

        &reflection.pyramid
      }
    };
    let nearest_depth: GraphTexture = bindings.import_view(graph, "water nearest depth", &pyramid.view);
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
      water_current: draw.targets.nothing,
      water_rays: StorageArrayMut::new(rays),
      water_seen: StorageValueMut::new(seen),
    };

    self.add_listing_batch_pass(
      graph
        .add_raster_pass("water reflection")
        .color(GraphColorAttachment::new(
          current,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .depth(GraphDepthAttachment::new_read_only(draw.targets.depth)),
      parameters,
      Some(listed.to_listed()),
      frame,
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
      frame,
      |it| &it.reflection_resolve,
    );
    // Whether any of the water showed, read back a frame or more late, which every pixel's trace waits for.
    reflection.visibility.add_readback(graph, seen);

    WaterReflected {
      blurred: self.add_blur_passes(graph, runtime, draw, &inputs),
      history: written,
    }
  }

  /// Blurs the history this frame wrote at half its size, only about the tiles the water may touch: down within them,
  /// across within the rows down reads. Answers it blurred.
  fn add_blur_passes<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    runtime: &mut GraphRuntime,
    draw: &WaterDraw<'a>,
    inputs: &WaterReflectionInputs<'a>,
  ) -> GraphTexture {
    let (width, height) = draw.targets.size;
    let half: (u32, u32) = (width.div_ceil(2), height.div_ceil(2));
    let tiles: &ScreenTiles = draw.water.get_tiles();
    let reach: u32 = (WaterBlurUniform::REACH * ScreenTiles::ROWS).div_ceil(half.1);
    let across: GraphTexture = self.blur.add(
      graph,
      runtime,
      WaterBlurWay {
        name: "water blur across",
        source: inputs.written,
        size: half,
        way: WaterBlurUniform::ACROSS,
        rects: tiles.grown(0, reach).get_rects(half),
        args: inputs.args,
      },
      inputs.refractive,
    );

    self.blur.add(
      graph,
      runtime,
      WaterBlurWay {
        name: "water blur down",
        source: across,
        size: half,
        way: WaterBlurUniform::DOWN,
        rects: tiles.get_rects(half),
        args: inputs.args,
      },
      inputs.refractive,
    )
  }
}
