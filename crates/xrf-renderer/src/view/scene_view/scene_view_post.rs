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
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::view::record::lighting_recorded::LightingRecorded;
use crate::view::record::scene_output::SceneOutput;
use crate::view::render_scene::RenderScene;
use crate::view::scene_view::SceneView;

impl SceneView {
  /// Records everything after the lighting: translucent surfaces, particles, volumetrics, rain, fog, bloom, distortion,
  /// the antialiasing or resolve, and the exposure.
  ///
  /// The finished frame, the image shown and the mip-chain bloom are written into `output`.
  pub(super) fn record_post<'a>(
    &'a self,
    scene: &'a RenderScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    lit_frame: LightingRecorded,
    shadowed: ShadowsRecorded,
    output: &mut SceneOutput,
  ) {
    let ViewRecord {
      passes,
      view,
      statics,
      lit,
      sky,
      ..
    } = record;
    let LightingRecorded {
      mut ray_guides,
      before_water,
      opaque,
      depth_with_water,
      ..
    } = lit_frame;
    let is_drawn: bool = !self.shared.is_wireframe;
    let translucent_draw: Option<(TranslucentDraw<'_>, SkyParameters<'_>)> = sky.filter(|_| is_drawn).map(|sky| {
      (
        TranslucentDraw::new(record, self.features.statics.get_draw_args(&statics)),
        sky,
      )
    });

    // The surfaces and the particles draw in a layer of display values, the glass over the scene itself.
    self
      .features
      .display_blend
      .add_surfaces(&mut *graph, record, |graph, layer| {
        let layered: Option<(TranslucentDraw<'_>, SkyParameters<'_>)> = translucent_draw.map(|(draw, sky)| {
          (
            TranslucentDraw {
              handles: layer.handles,
              ..draw
            },
            sky,
          )
        });

        if let Some((draw, sky)) = &layered {
          self.features.translucency.add_passes(&mut *graph, passes, draw, *sky);
        }

        if is_drawn && self.features.particles.is_drawing() {
          self.features.particles.add_passes(
            GraphDeclaration::new(&mut *graph, bindings, runtime),
            layer,
            scene.level.particles.get_surfaces(),
          );
        }

        if let Some((draw, sky)) = &layered {
          self
            .features
            .translucency
            .add_sorted(GraphDeclaration::new(graph, bindings, runtime), passes, draw, *sky);
        }
      });

    if let Some((draw, sky)) = &translucent_draw {
      let translucency: &TranslucencyFeature = &self.features.translucency;

      translucency.add_glass(GraphDeclaration::new(graph, bindings, runtime), passes, draw, *sky, lit);
      translucency.add_distortion(graph, passes, draw, *sky);
    }

    // Volumetrics, flares, bloom and the resolve, recorded beside the forward passes.
    graph.begin_group("effects");

    // The next frame's reflections read the scene with water and particles but without the volumetric light, rain and
    // flares, which belong to this camera. The target drawn so far is kept for them (`PreviousFrame`), and the frame
    // continues in the one this frame's reflections have already read.
    let record: ViewRecord<'a> = self.stages.effects.add_volumetric(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      ShaftInputs {
        lights: &self.features.lights,
        atlas: scene.light_shadows.get_atlas(),
      },
    );

    if self.features.rain.is_raining() {
      self
        .features
        .display_blend
        .add_rain(&mut *graph, record, |graph, layer| {
          self.features.rain.add_passes(
            GraphDeclaration::new(graph, bindings, runtime),
            layer,
            RainShadowMaps::of(&shadowed),
          );
        });
    }

    let handles: ViewTargetHandles = record.handles;

    self
      .stages
      .effects
      .add_thunder(GraphDeclaration::new(graph, bindings, runtime), record);

    ResolveFeature::add_transparency_guide(&mut *graph, handles, &mut ray_guides, before_water);

    // The fog scatters into its own target, which every later pass reads as the scene.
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
    // Water pixels use the motion of the water's surface rather than of what lies under it.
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

    // The mip-chain bloom reads the resolved image before the rain streaks are drawn over it.
    let mip_chain_bloom: Option<GraphTexture> =
      self
        .features
        .bloom
        .add_mip_chain_passes(GraphDeclaration::new(graph, bindings, runtime), record, chain.shown);

    // A selected translucent surface is marked for the outline only after the mip-chain bloom has read the marks.
    if let (Some((draw, _)), Some(_)) = (&translucent_draw, self.features.overlays.get_selection_color()) {
      self
        .features
        .translucency
        .add_selection_passes(&mut *graph, passes, draw);
    }

    // Refractive streaks are drawn after the resolve, so no history carries them.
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
