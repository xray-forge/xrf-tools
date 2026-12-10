use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::effects::rain::shadow::rain_shadow_maps::RainShadowMaps;
use crate::feature::effects::translucency::translucency_feature::TranslucencyFeature;
use crate::feature::effects::translucency::translucent_draw::TranslucentDraw;
use crate::feature::image::image_chain::ImageChain;
use crate::feature::image::resolve::resolve_feature::ResolveFeature;
use crate::feature::view::record::shadows_recorded::ShadowsRecorded;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::volumetric::shaft_inputs::ShaftInputs;
use crate::frame::targets::texture_copy::add_texture_copy;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::scene::level::level_scene::LevelScene;
use crate::view::record::lighting_recorded::LightingRecorded;
use crate::view::record::scene_output::SceneOutput;
use crate::view::scene_view::SceneView;

impl SceneView {
  /// The post group: the translucent surfaces and the particles, the reflections' source for the next frame, the light
  /// volumes and the sun shafts, the rain and the thunder, the frame after its transparent layers for ray
  /// reconstruction, the flares, the fog, the engine's bloom, the distortion, the antialiasing, the resolve, the
  /// mip-chain bloom from the resolved image and the selection, the streaks over it and the exposure; the finished
  /// frame, the image shown and the mip-chain bloom written into `output`.
  pub(super) fn record_post<'a>(
    &'a self,
    scene: &'a LevelScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    lit_frame: LightingRecorded<'a>,
    shadowed: ShadowsRecorded,
    output: &mut SceneOutput,
  ) {
    let ViewRecord {
      passes,
      view,
      handles,
      statics,
      lit,
      ..
    } = record;
    let LightingRecorded {
      mut ray_guides,
      before_water,
      opaque,
      depth_with_water,
      source,
      sky,
      ..
    } = lit_frame;
    let is_drawn: bool = !self.shared.is_wireframe;
    let translucent_draw: Option<(TranslucentDraw<'_>, SkyParameters<'_>)> = sky
      .filter(|_| is_drawn && self.features.sky.get_views().is_some())
      .map(|sky| {
        (
          TranslucentDraw::new(record, self.features.statics.get_draw_args(&statics)),
          sky,
        )
      });

    if let Some((draw, sky)) = &translucent_draw {
      self.features.translucency.add_passes(&mut *graph, passes, draw, *sky);
    }

    if is_drawn && self.features.particles.is_drawing() {
      self.features.particles.add_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        scene.particles.get_surfaces(),
      );
    }

    if let Some((draw, sky)) = &translucent_draw {
      let translucency: &TranslucencyFeature = &self.features.translucency;

      translucency.add_sorted(GraphDeclaration::new(graph, bindings, runtime), passes, draw, *sky);
      translucency.add_glass(GraphDeclaration::new(graph, bindings, runtime), passes, draw, *sky, lit);
      translucency.add_distortion(graph, passes, draw, *sky);
    }

    // What a reflection reads a frame later: the scene with the water and the particles drawn, before the sun shafts,
    // the rain and the flares, which belong to this camera and not to what it reflects. The depth it stood on is the
    // target itself, which the reflections keep at the frame's end.
    if let Some(source) = source {
      add_texture_copy(&mut *graph, "reflection source scene", handles.scene, source.scene);
    }

    // The volumetrics, the flares and the bloom, then the resolve, recorded beside the forward passes.
    graph.begin_group("effects");

    self.stages.effects.add_shafts(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      ShaftInputs {
        lights: &self.features.lights,
        atlas: scene.light_shadows.get_atlas(),
        reflected: source.map(|source| source.scene),
      },
    );
    self.features.rain.add_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      RainShadowMaps::of(&shadowed),
    );
    self
      .stages
      .effects
      .add_thunder(GraphDeclaration::new(graph, bindings, runtime), record);

    ResolveFeature::add_transparency_guide(&mut *graph, handles, &mut ray_guides, before_water);

    // The fog scatters into a target of its own, which every pass after it takes as the scene.
    let record: ViewRecord<'a> = self
      .stages
      .effects
      .add_over_lit(GraphDeclaration::new(graph, bindings, runtime), record);
    let handles: ViewTargetHandles = record.handles;

    self
      .features
      .bloom
      .add_engine_passes(GraphDeclaration::new(graph, bindings, runtime), passes, handles);

    graph.begin_group("resolve");

    self
      .features
      .present
      .add_distortion_pass(GraphDeclaration::new(graph, bindings, runtime), passes, view, handles);

    let smoothed: GraphTexture =
      self
        .stages
        .image
        .add_antialiasing(GraphDeclaration::new(graph, bindings, runtime), passes, handles);
    // The water's pixels carried by its surface rather than by what lies under it.
    let surfaced: ViewTargetHandles = ViewTargetHandles {
      depth: depth_with_water.unwrap_or(handles.depth),
      ..handles
    };
    let mut chain: ImageChain = self.features.resolve.add_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      ViewRecord {
        handles: surfaced,
        ..record
      },
      smoothed,
      opaque,
      ray_guides,
    );

    chain =
      self
        .stages
        .image
        .add_over_resolved(GraphDeclaration::new(graph, bindings, runtime), passes, surfaced, chain);

    // The mip-chain bloom from the resolved image the present shows, before the streaks laid over it.
    let mip_chain_bloom: Option<GraphTexture> =
      self
        .features
        .bloom
        .add_mip_chain_passes(GraphDeclaration::new(graph, bindings, runtime), record, chain.shown);

    // A selected translucent surface, glass, marked where the present outlines the selection, once the mip-chain
    // bloom has read the marks.
    if let (Some((draw, _)), Some(_)) = (&translucent_draw, self.features.overlays.get_selection_color()) {
      self
        .features
        .translucency
        .add_selection_passes(&mut *graph, passes, draw);
    }

    // The refractive streaks over what the resolve shows, so no history carries them.
    chain = chain.lay(self.features.rain.add_over_resolved(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      RainShadowMaps::of(&shadowed),
      chain,
    ));

    self
      .features
      .exposure
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), record);

    output.scene = chain.resolved;
    output.shown = chain.shown;
    output.indirect_light = lit_frame.indirect_light.unwrap_or(handles.nothing);
    output.reflections = lit_frame
      .reflections
      .map_or(record.untraced, |reflections| reflections.radiance);
    output.reflection_ends = lit_frame
      .reflections
      .map_or(handles.nothing, |reflections| reflections.ends);
    output.bloom = mip_chain_bloom.unwrap_or(handles.bloom[0]);
  }
}
