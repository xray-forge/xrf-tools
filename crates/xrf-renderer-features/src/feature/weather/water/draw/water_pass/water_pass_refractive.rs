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
  /// Adds the refractive water: the scene copy when the resolve made none, the reflection with its blur, then the
  /// surface. Adds nothing without the indirect arguments of the depth pass.
  pub(super) fn add_refractive_passes<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    bindings: &mut GraphBindings<'a>,
    runtime: &mut GraphRuntime,
    draw: &WaterDraw<'a>,
    frame: &WaterFrameHandles<'a>,
  ) {
    let water: &WaterFeature = draw.water;
    // Set by the depth pass when any water is visible. The copy and the blur draw by it, so fully hidden water costs
    // neither.
    let Some(args) = frame.drawn else {
      return;
    };
    // The copy that the resolve made, else the water's own.
    let scene: GraphTexture = draw
      .before_water
      .unwrap_or_else(|| self.indirect.add_scene_copy(graph, draw.targets, args));
    let refractive: UniformBinding<RefractiveWaterUniform> = runtime.push_uniform(water.get_refractive_uniform());
    let mut import = |label: &'static str, view: &'a wgpu::TextureView| bindings.import_view(graph, label, view);
    // The reflection needs the nearest depth, which the scene phase reduces whenever the water reflects.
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
