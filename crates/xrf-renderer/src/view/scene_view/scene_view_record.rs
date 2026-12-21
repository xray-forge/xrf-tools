use xrf_renderer_core::{
  FrameGraph, GraphColorAttachment, GraphDeclaration, GraphTexture, GraphTextureDescriptor, UniformBinding,
};

use crate::feature::effects::rain::shadow::rain_shadow_textures::RainShadowTextures;
use crate::feature::image::resolve::before_water_readers::BeforeWaterReaders;
use crate::feature::lighting::combine::combine_inputs::CombineInputs;
use crate::feature::lighting::direct_light_recorded::DirectLightRecorded;
use crate::feature::lighting::lights::draw::light_buffers::LightBuffers;
use crate::feature::lighting::lights::draw::light_draw_inputs::LightDrawInputs;
use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::sun::direct_light_inputs::DirectLightInputs;
use crate::feature::scene::drawable::casters::drawable_kind_ref::DrawableKindRef;
use crate::feature::scene::drawable::draw::drawable_kind_readied::DrawableKindReadied;
use crate::feature::scene::drawable::draw::drawable_kind_source::DrawableKindSource;
use crate::feature::scene::drawable::drawable_kind_traced::DrawableKindTraced;
use crate::feature::scene::quad_overdraw::quad_overdraw_parameters::QuadOverdrawParameters;
use crate::feature::scene::quad_overdraw::quad_overdraw_pass::QuadOverdrawPass;
use crate::feature::scene::statics::cull::static_occlusion_uniform::StaticOcclusionUniform;
use crate::feature::tracing::ray_guides::ray_guide_inputs::RayGuideInputs;
use crate::feature::tracing::ray_guides::ray_guides::RayGuides;
use crate::feature::tracing::reflection_probe::reflection_probe_cube::ReflectionProbeCube;
use crate::feature::tracing::reflections::reflection_inputs::ReflectionInputs;
use crate::feature::tracing::reflections::reflection_source::ReflectionSource;
use crate::feature::tracing::reflections::reflections_recorded::ReflectionsRecorded;
use crate::feature::tracing::rtgi::rtgi_output::RtgiOutput;
use crate::feature::tracing::view_tlas::traced_scene::TracedScene;
use crate::feature::tracing::view_tlas::view_tlas_feature::ViewTlasFeature;
use crate::feature::view::record::lighting_handles::LightingHandles;
use crate::feature::view::record::shadows_recorded::ShadowsRecorded;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::feature::weather::sky::sky_views::SkyViews;
use crate::feature::weather::water::water_inputs::WaterInputs;
use crate::feature::weather::wet::puddles::level_surface::LevelSurface;
use crate::feature::weather::wet::puddles::level_surface_textures::LevelSurfaceTextures;
use crate::feature::weather::wet::wet_targets::WetTargets;
use crate::feature::weather::wet::wet_uniform::WetUniform;
use crate::frame::targets::view_targets::ViewTargets;
use crate::pass::level_passes::LevelPasses;
use crate::scene::level::level_scene::LevelScene;
use crate::view::record::lighting_recorded::LightingRecorded;
use crate::view::record::readied_frame::ReadiedFrame;
use crate::view::record::scene_recorded::SceneRecorded;
use crate::view::scene_view::SceneView;

impl SceneView {
  /// Declares the quad overdraw where the view shows it and the device names triangles: the static scene's and the
  /// drawable kinds' draws replayed over the frame's depth into one target of triangle ids, then each pixel's quad's
  /// triangles counted into `light`, which the sun and the lamps left nought.
  fn add_quad_overdraw<'a>(
    &'a self,
    graph: &mut FrameGraph<'a>,
    record: ViewRecord<'a>,
    kinds: &[DrawableKindReadied<'a>],
    light: GraphTexture,
  ) {
    let passes: LevelPasses<'a> = record.passes;
    if !self.features.statics.is_quad_overdrawn() || !passes.scene.gbuffer.can_identify_triangles() {
      return;
    }

    let (width, height) = record.handles.size;
    let triangle_ids: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "triangle ids",
      width,
      height,
      QuadOverdrawPass::TRIANGLE_IDS,
    ));

    self
      .features
      .statics
      .add_triangle_ids(&mut *graph, record, triangle_ids);
    for kind in kinds {
      kind.add_triangle_ids(&mut *graph, record, triangle_ids);
    }

    let parameters: QuadOverdrawParameters = QuadOverdrawParameters { triangle_ids };

    graph
      .add_raster_pass("quad overdraw")
      .parameters(&parameters)
      .color(GraphColorAttachment::new(light, wgpu::LoadOp::Load))
      .record(move |context| passes.scene.quad_overdraw.record(context, &parameters));
  }

  /// Declares the direct light: the lights binned into the view's clusters, the sun with its contact shadows drawn into
  /// the light target, every light drawn over it, and the binning's overflow read back. Answers how much of the sun
  /// reaches each pixel.
  fn add_direct_light<'a>(
    &'a self,
    scene: &'a LevelScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    traced: Option<TracedScene<'a>>,
    wet: WetTargets,
  ) -> GraphTexture {
    let lights: &'a LightsFeature = &self.features.lights;
    let buffers: LightBuffers =
      lights.add_binning_passes(GraphDeclaration::new(graph, bindings, runtime), record.passes);
    let direct: DirectLightRecorded = self.stages.lighting.add_direct(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      DirectLightInputs {
        traced,
        wet,
        filter_reach: self.features.shadows.get_values().filter_reach,
      },
    );

    lights.add_draw_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      LightDrawInputs {
        atlas: scene.light_shadows.get_atlas(),
        buffers,
        wet,
        contact: direct.contact,
        contact_lights: direct.contact_lights,
        // The shadowed lights traced where DLSS ray reconstruction denoises them, their atlas faces otherwise.
        traced: traced.filter(|_| self.shared.resolve.is_ray_reconstructed),
        noise_frame: self.shared.resolve.noise_frame,
      },
    );
    lights.add_overflow_pass(&mut *graph, buffers);

    direct.sun_seen
  }

  /// The lighting every lit pass binds: the view's lighting uniform, the exposure, the material table and the sun's
  /// shadow maps with what they were drawn with.
  pub(super) fn import_lighting<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
  ) -> LightingHandles<'a> {
    LightingHandles {
      lighting: runtime.push_uniform(&self.shared.lighting),
      exposure: bindings.import_buffer(&mut *graph, "exposure", &self.features.exposure.state),
      material_lut: bindings.import_view(&mut *graph, "material table", &passes.lighting.table.view),
      brdf_table: bindings.import_view(&mut *graph, "brdf table", &passes.lighting.brdf_table.view),
      lut_sampler: &passes.lighting.table.sampler,
      sun_maps: SunShadowMapParameters::import(
        &mut *graph,
        &mut *bindings,
        &self.features.shadows,
        &passes.stand_ins.depth_layers,
      ),
      sun_statics: SunShadowMapParameters::import_statics(
        &mut *graph,
        &mut *bindings,
        &self.features.shadows,
        &passes.stand_ins.depth_layers,
      ),
      shadows: runtime.push_uniform(self.features.shadows.get_values()),
      shadow_compare: passes.lighting.sun.get_compare(),
    }
  }

  /// The scene's group, in the phases every drawable kind draws by: the distortion cleared, the kinds readied, the
  /// static scene culled and drawn into the G-buffer, the kinds culled against its depth, their casters stood and drawn,
  /// the nearest depth's pyramid reduced over them all, the wall marks and the sky's motion. Answers the kinds as the
  /// frame readied them and the pyramid.
  pub(super) fn record_scene<'a>(
    &'a self,
    scene: &'a LevelScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
  ) -> SceneRecorded<'a> {
    let ViewRecord {
      passes,
      view,
      textures,
      handles,
      statics,
      ..
    } = record;
    let is_drawn: bool = !self.shared.is_wireframe;

    ViewTargets::add_distortion_clear(&mut *graph, handles);

    let mut kinds: Vec<DrawableKindReadied<'a>> =
      DrawableKindSource::list(&self.features.grass, &self.features.movable, scene, passes)
        .into_iter()
        .filter_map(|kind| kind.add_ready(GraphDeclaration::new(graph, bindings, runtime)))
        .collect();

    self
      .features
      .statics
      .add_gbuffer_passes(GraphDeclaration::new(graph, bindings, runtime), record);
    if is_drawn {
      self
        .stages
        .scene
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), record);
    }

    // The kinds are culled once the static scene's depth is reduced, so what stands behind it draws nothing; then their
    // casters stand, which the sun's cascades, the lamps' faces and the trace draw.
    if !kinds.is_empty() {
      let occlusion: UniformBinding<StaticOcclusionUniform> =
        runtime.push_uniform(&self.features.statics.get_frame_occlusion());

      for kind in &kinds {
        kind.add_cull(&mut *graph, statics.pyramid, occlusion);
      }
    }

    for kind in &mut kinds {
      kind.add_casters(GraphDeclaration::new(graph, bindings, runtime));
    }

    self.features.statics.add_stats_pass(&mut *graph, &statics);

    if is_drawn {
      for kind in &kinds {
        kind.add_draw(&mut *graph, handles, view, textures);
      }
    }

    // The depth the reflections and the water walk their rays over, every opaque kind in it, while either does.
    let is_walked: bool = self.features.reflections.get_trace().is_some() || self.features.water.is_reflecting();
    let nearest_depth: Option<GraphTexture> = is_walked
      .then(|| {
        self
          .features
          .nearest_depth
          .add_passes(GraphDeclaration::new(graph, bindings, runtime), passes, handles.depth)
      })
      .flatten();

    if is_drawn {
      self.features.statics.add_wallmark_passes(&mut *graph, record);
      self.features.sky.add_motion_pass(&mut *graph, passes, view, handles);
    }

    SceneRecorded { kinds, nearest_depth }
  }

  /// The shadows' group: the cull of every shadow view, then the sun's cascades with what the drawable `kinds` cast, the
  /// rain shadow map while it rains or the surfaces are wet, the level's surface the puddled wetting places its puddles
  /// by, and the lamps' faces where this view draws the scene's first (as `frame` notes).
  pub(super) fn record_shadows<'a>(
    &'a self,
    scene: &'a LevelScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    kinds: &[DrawableKindReadied<'a>],
    frame: &ReadiedFrame,
  ) -> ShadowsRecorded {
    // Every shadow view's cull, before any of them draws.
    self.features.shadow_culls.add_cull_pass(
      GraphDeclaration::new(graph, bindings, runtime),
      &record.statics,
      record.shadow_culls,
      (&record.passes.scene.cull, record.cull),
    );

    let casters: Vec<DrawableKindRef<'a>> = kinds
      .iter()
      .filter_map(|kind| kind.get_shadow_casters(GraphDeclaration::new(graph, bindings, runtime), record))
      .collect();

    self
      .features
      .shadows
      .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, &casters);

    // The rain shadow map, which its passes draw and reduce and the rain and the wet surfaces read.
    let covers: Option<RainShadowTextures> = self
      .features
      .rain_shadow_map
      .as_ref()
      .filter(|_| self.features.rain.is_raining() || self.features.wet.is_wet())
      .map(|rain_shadow_map| rain_shadow_map.add_passes(GraphDeclaration::new(graph, bindings, runtime), record));
    let wet: Option<UniformBinding<WetUniform>> = self.features.wet.push_uniform(runtime);
    // The level's surface seen from overhead, its lowest heights, its puddle sites and its water, which the puddled
    // wetting places its puddles by.
    let surface: LevelSurfaceTextures = LevelSurface::add_surface_passes(
      self
        .features
        .level_surface
        .as_ref()
        .filter(|_| self.features.wet.is_puddled()),
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      wet,
      self.features.water.get_uniform(),
    );

    if frame.is_scene_recorder {
      scene
        .light_shadows
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, &casters);
    }

    ShadowsRecorded { covers, wet, surface }
  }

  /// The lighting's group and the reflections': the scene's trace, the lights and the sun, the sky, the traced indirect
  /// light, the reflections and combine, the guides ray reconstruction reads, the frame copied before the water, and
  /// the water.
  pub(super) fn record_lighting<'a>(
    &'a self,
    scene: &'a LevelScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    record: ViewRecord<'a>,
    SceneRecorded { kinds, nearest_depth }: &SceneRecorded<'a>,
    wet: WetTargets,
    rings: GraphTexture,
  ) -> LightingRecorded<'a> {
    let ViewRecord { handles, statics, .. } = record;
    let nearest_depth: Option<GraphTexture> = *nearest_depth;
    // Each kind's part of the scene's trace, where the view traces it, recorded whether or not the kind readied: the
    // trace's shaders bind it regardless.
    let mut kinds_traced: Vec<DrawableKindTraced> = Vec::new();

    if let Some(trace) = ViewTlasFeature::get_scene_trace(scene, record.passes) {
      for kind in DrawableKindSource::list(&self.features.grass, &self.features.movable, scene, record.passes) {
        kinds_traced.extend(kind.add_trace(
          GraphDeclaration::new(graph, bindings, runtime),
          record,
          kinds,
          trace.get_empty(),
        ));
      }
    }

    // The scene's trace, which RTAO, the reflections and the water trace their rays through.
    let traced: Option<TracedScene<'_>> = self.features.view_tlas.add_scene_trace(
      scene,
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      &self.features.lights,
      &kinds_traced,
    );
    let sun_seen: GraphTexture = self.add_direct_light(
      scene,
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      traced,
      wet,
    );

    // The occlusion and the indirect light recorded beside the lights, so neither group bounds the frame's encoding.
    graph.begin_group("occlusion");

    let mut indirect_light: Option<GraphTexture> =
      self
        .stages
        .lighting
        .add_occlusion(GraphDeclaration::new(graph, bindings, runtime), record, traced);

    self
      .features
      .statics
      .add_overdraw_pass(&mut *graph, record, handles.light);
    self.add_quad_overdraw(&mut *graph, record, kinds, handles.light);
    self.features.grass.add_slot_light(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      scene.grass.get_level(),
      handles.light,
    );
    self.stages.scene.add_ai_map(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      scene.ai_map.as_ref(),
      handles.light,
    );
    let reflection_probe: &ReflectionProbeCube = &self.features.reflection_probe;
    let sky: Option<SkyParameters<'_>> = self.features.sky.add_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      reflection_probe.is_active().then_some(reflection_probe),
    );
    let mut reflections: Option<ReflectionsRecorded> = None;
    let mut ray_guides: Option<RayGuides> = None;

    // The reflections and combine record in a group of their own, encoded beside the lights before them.
    graph.begin_group("reflections");

    // The last frame's scene and depth the reflections keep: read by this frame's hits, written again after the
    // particles draw.
    let source: Option<ReflectionSource> = self
      .features
      .reflections
      .import_source(GraphDeclaration::new(graph, bindings, runtime));

    if let Some(sky) = sky {
      // The traced indirect light, where it is traced, in place of the bitmask's.
      let indirect: Option<RtgiOutput> =
        self
          .stages
          .lighting
          .add_rtgi(GraphDeclaration::new(graph, bindings, runtime), record, sky, traced);

      indirect_light = indirect.map(|indirect| indirect.light).or(indirect_light);

      reflections = self.features.reflections.add_passes(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        ReflectionInputs {
          wet,
          source,
          sky,
          scene_trace: traced,
          nearest_depth,
        },
      );

      // The sky as drawn: its textures smoothed where they band, while the debanding smooths.
      let drawn: SkyParameters<'_> =
        self
          .features
          .sky
          .add_drawn_sky(GraphDeclaration::new(graph, bindings, runtime), record.passes, sky);

      self.stages.lighting.add_combine(
        GraphDeclaration::new(graph, bindings, runtime),
        record,
        drawn,
        CombineInputs {
          indirect_light,
          reflections: reflections.map(|reflections| reflections.radiance),
          wet,
          sun_seen,
        },
      );
      ray_guides = self.features.resolve.add_guide_passes(
        &mut *graph,
        record,
        RayGuideInputs {
          wet,
          reflections,
          indirect,
        },
      );
    }

    let water_views: Option<&SkyViews> = self.features.sky.get_views();
    // Shared by the refractive water where taken; where not, the water copies the frame itself where any of it draws.
    let before_water: Option<GraphTexture> = self.features.resolve.add_before_water(
      &mut *graph,
      handles,
      BeforeWaterReaders {
        is_guided: ray_guides.is_some(),
      },
    );
    let opaque: Option<GraphTexture> = self.features.resolve.add_reactive_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      handles.scene,
      before_water,
    );

    let depth_with_water: Option<GraphTexture> = self.features.water.add_passes(
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      WaterInputs {
        views: water_views,
        before_water,
        args: self.features.statics.get_draw_args(&statics),
        guides: ray_guides,
        rings,
        sun_seen,
        sky,
        traced,
        nearest_depth,
      },
    );

    LightingRecorded {
      indirect_light,
      reflections,
      sky,
      ray_guides,
      before_water,
      opaque,
      depth_with_water,
      source,
    }
  }
}
