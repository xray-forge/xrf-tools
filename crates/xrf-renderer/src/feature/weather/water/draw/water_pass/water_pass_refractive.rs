use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphColorAttachment, GraphDeclaration, GraphRuntime, GraphTexture, UniformBinding,
};

use crate::feature::weather::water::draw::water_draw::WaterDraw;
use crate::feature::weather::water::draw::water_frame_handles::WaterFrameHandles;
use crate::feature::weather::water::draw::water_pass::WaterPass;
use crate::feature::weather::water::reflection::water_reflected::WaterReflected;
use crate::feature::weather::water::reflection::water_reflection::WaterReflection;
use crate::feature::weather::water::reflection::water_reflection_inputs::WaterReflectionInputs;
use crate::feature::weather::water::refractive::refractive_water_parameters::RefractiveWaterParameters;
use crate::feature::weather::water::refractive::refractive_water_uniform::RefractiveWaterUniform;
use crate::feature::weather::water::water_feature::WaterFeature;

impl WaterPass {
  /// Declares the refractive water over the frame's copy before it, which it refracts: the copy where the resolve takes
  /// none, its reflection and the reflection's blur while it reflects, then its surface; nothing without the arguments
  /// its depth pass set.
  pub(super) fn add_refractive_passes<'a>(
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
    // Reflected only over the frame's nearest depth, which the scene phase reduces wherever the water reflects.
    let reflected: Option<(&'a WaterReflection, GraphTexture)> = water.get_reflection().zip(draw.nearest_depth);
    let reflection: Option<WaterReflectionInputs<'a>> = reflected.map(|(reflection, nearest_depth)| {
      let [written, read]: [GraphTexture; 2] = reflection
        .histories
        .get_sides()
        .map(|side| import("water reflection", &side.view));

      WaterReflectionInputs {
        refractive,
        scene,
        reflection,
        written,
        read,
        args,
        nearest_depth,
      }
    });

    let WaterReflected { blurred, history } = match reflection {
      Some(inputs) => self.add_reflection_passes(GraphDeclaration::new(graph, bindings, runtime), draw, frame, inputs),
      None => WaterReflected {
        blurred: draw.targets.nothing,
        history: draw.targets.nothing,
      },
    };

    let mut import = |label: &'static str, view: &'a wgpu::TextureView| bindings.import_view(graph, label, view);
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
      perlin_map: import("water perlin", &self.maps.perlin),
      sun_seen: draw.sun_seen,
      wave_map: import("water normal", &self.maps.normal),
      wind_map: import("water wind", &self.maps.wind),
      caustics_map: import("water caustics", &self.maps.caustics),
      height_map: import("water height", &self.maps.height),
      ripple_map: import("water ripples", &self.maps.ripples),
      rain_rings: draw.rings,
    };

    match draw.guides.filter(|_| self.pipelines.refractive_guided.is_some()) {
      Some(guides) => self.add_batch_pass(
        Self::begin_surface_pass(graph, draw)
          .color(GraphColorAttachment::new(guides.specular_albedo, wgpu::LoadOp::Load))
          .color(GraphColorAttachment::new(guides.normals, wgpu::LoadOp::Load))
          .color(GraphColorAttachment::new(guides.hit_distance, wgpu::LoadOp::Load)),
        parameters,
        frame,
        |it| it.refractive_guided.as_ref().unwrap_or(&it.refractive),
      ),
      None => self.add_batch_pass(Self::begin_surface_pass(graph, draw), parameters, frame, |it| {
        &it.refractive
      }),
    }
  }
}
