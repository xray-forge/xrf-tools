use std::sync::Arc;
use std::time::Instant;

use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelWeather, RenderLighting, RenderRect, RenderViewOptions, WeatherTextureKind,
};
use xrf_renderer_core::{GraphDeclaration, GraphTexture};

use crate::feature::effects::rain::shadow::rain_shadow_maps::RainShadowMaps;
use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::present::display::display_mode::DisplayMode;
use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::view::record::shadows_recorded::ShadowsRecorded;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_frame::ViewFrame;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::weather::wet::wet_targets::WetTargets;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::readback::pick_pass::PickPass;
use crate::frame::static_scene_handles::StaticSceneHandles;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;
use crate::frame::timing::frame_clock::FrameClock;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_prepare::LevelPrepare;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::page::helpers::view::helper_marks_pass::HelperMarksPass;
use crate::scene::level::scene_asks::SceneAsks;
use crate::scene::level::view_time::ViewTime;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::view::record::lighting_recorded::LightingRecorded;
use crate::view::record::readied_frame::ReadiedFrame;
use crate::view::record::scene_output::SceneOutput;
use crate::view::record::scene_recorded::SceneRecorded;
use crate::view::scene_features::SceneFeatures;
use crate::view::view_audit::ViewAudit;
use crate::view::view_pick::ViewPick;
use crate::view::view_settle::ViewSettle;
use crate::view::view_stages::ViewStages;

mod scene_view_controls;
mod scene_view_overlays;
mod scene_view_picks;
mod scene_view_post;
mod scene_view_prepare;
mod scene_view_record;
mod scene_view_reports;
mod scene_view_time_sliced;

/// A scene as one viewport draws it: the values its units share this frame (`ViewFrame`), its targets, its units shared
/// across its frame's parts (`SceneFeatures`) and its stages (`ViewStages`), whose units draw in one part alone; each
/// unit keeps what it keeps between frames. The scene (`LevelScene`) is shared by every view of it and passed in; this
/// prepares the view's frame from it and records it into the frame's graph.
pub(crate) struct SceneView {
  /// The values every unit reads this frame.
  shared: ViewFrame,
  /// The G-buffer, depth, light and scene it draws into, once its size is known.
  targets: Option<ViewTargets>,
  /// Whether this frame's prepare remade the targets at a new size, leaving what the old size keyed unused.
  is_resized: bool,
  /// Its units shared across its frame's parts.
  features: SceneFeatures,
  /// Its units drawing in one part of its frame alone, by part.
  stages: ViewStages,
  /// The time its frames are drawn at: its scene's, or a step a frame of its own.
  clock: FrameClock,
  /// Level time of the last frame, which units step from; none before the first frame and after a motion restart.
  last_time: Option<LevelTime>,
  /// The level's time its frames stand still at; none for the level's own.
  held_time: Option<LevelTime>,
  /// How far it has caught up with its camera's cuts.
  settle: ViewSettle,
  /// The cuts its lighting made as of its last frame (`RenderViewFrame::lighting_cuts`).
  lighting_cuts: u64,
  /// What it owed again after its latest cut settled.
  audit: ViewAudit,
  /// How far this frame fades to black, as its camera's host covers a jump (`CameraFrame::fade`).
  fade: f32,
}

impl SceneView {
  /// A view of a scene, nothing of it drawn yet.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, view_layout: &wgpu::BindGroupLayout) -> Self {
    Self {
      shared: ViewFrame::default(),
      targets: None,
      is_resized: false,
      features: SceneFeatures::new(device, queue, view_layout),
      stages: ViewStages::new(),
      clock: FrameClock::default(),
      last_time: None,
      held_time: None,
      settle: ViewSettle::default(),
      lighting_cuts: 0,
      audit: ViewAudit::default(),
      fade: 0.0,
    }
  }

  /// Asks for the textures its weather draws with: the rain's, the bolts', the flares' and the sky's.
  pub(crate) fn request_textures(
    &mut self,
    scene: &LevelScene,
    weather_textures: &mut WeatherTextureCache,
    lighting: &RenderLighting,
    weather: Option<&Arc<RenderLevelWeather>>,
    options: &RenderViewOptions,
  ) {
    let assets: Arc<dyn RenderAssetSource> = Arc::clone(&scene.source) as Arc<dyn RenderAssetSource>;

    if let Some(rain) = weather.and_then(|weather| weather.rain.as_ref())
      && lighting.rain.is_some()
      && options.mode.is_lit
    {
      weather_textures.request(&rain.streak, WeatherTextureKind::Flat, &assets);

      if let Some(drop) = &rain.drop {
        weather_textures.request(&drop.texture, WeatherTextureKind::Flat, &assets);
      }

      if let Some(wet) = weather.and_then(|weather| weather.wet.as_ref()) {
        weather_textures.request(&wet.splash, WeatherTextureKind::Volume, &assets);
        weather_textures.request(&wet.flow, WeatherTextureKind::Flat, &assets);
      }
    }

    // Every bolt's textures are held while the level's weather has bolts, so a strike has them.
    if let Some(thunder) = weather.and_then(|weather| weather.thunder.as_ref())
      && options.mode.is_lit
    {
      let references = thunder.models.iter().map(|model| model.mesh.texture.as_str()).chain(
        thunder
          .bolts
          .values()
          .flat_map(|bolt| [bolt.top.texture.as_str(), bolt.center.texture.as_str()]),
      );

      for reference in references.filter(|reference| !reference.is_empty()) {
        weather_textures.request(reference, WeatherTextureKind::Flat, &assets);
      }
    }

    if options.mode.is_lit && options.show.is_sky_visible {
      self
        .stages
        .effects
        .request_textures(lighting, weather, weather_textures, &assets);
      weather_textures.request_sky(&lighting.sky, options.show.is_clouded, &assets);
    } else {
      // The irradiance cubes light the hemisphere whether or not the sky is drawn.
      for reference in lighting.sky.environments.iter().flatten() {
        weather_textures.request(reference, WeatherTextureKind::Cube, &assets);
      }
    }
  }

  /// Sizes the targets to the viewport and readies every unit's frame, in the order each reads what an earlier one
  /// decided: the resolve's decisions, the weather and the sky, the lighting the passes read, the scene, the view's own
  /// units, then the lighting's stage. Answers what it asks of the scene, which settles every view's asks before each
  /// finishes its frame (`finish_prepare`).
  pub(crate) fn prepare(
    &mut self,
    scene: &LevelScene,
    encoder: &mut FrameEncoder,
    frame: &ViewPrepare<'_>,
  ) -> SceneAsks {
    xrf_profiler::scope!("prepare view");

    let (width, height) = frame.drawn;

    self.is_resized = !self.targets.as_ref().is_some_and(|it| it.is_sized(width, height));

    if self.is_resized {
      self.targets = Some(ViewTargets::new(frame.device, width, height));
      self.features.statics.fit(frame.device, (width, height));
    }

    if let Some(targets) = &mut self.targets {
      targets.fit_previous(frame.device, ReflectionTrace::new(frame.options).is_some());
    }

    let time: LevelTime = self.held_time.unwrap_or_else(|| scene.get_time());
    let level: LevelPrepare = LevelPrepare::of(
      scene,
      frame.view,
      ViewTime {
        now: time,
        previous: self.last_time.replace(time),
      },
    );
    let now: Instant = self.clock.tick(scene.get_now());

    self.decide(frame, now);

    let lighting_frame: LightingFrame = self.prepare_weather(scene, frame, &level, now);

    self.prepare_lighting(frame, &lighting_frame, &level);
    self
      .features
      .overlays
      .follow_skeletons(scene, frame.device, &mut *encoder);

    let lights: LightAsks = self.prepare_scene(scene, frame, &lighting_frame, &level);

    self.prepare_view(scene, encoder, frame, &level);
    self.stages.lighting.prepare(frame, &self.shared);

    SceneAsks { lights }
  }

  /// Whether this frame's [`Self::prepare`] remade the targets at a new size.
  pub(crate) fn is_resized(&self) -> bool {
    self.is_resized
  }

  /// Writes the lights and fills the particle quads once the scene has settled every view's asks
  /// (`LevelScene::settle`); [`Self::finish_present`] follows.
  pub(crate) fn finish_prepare(
    &mut self,
    scene: &LevelScene,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    options: &RenderViewOptions,
    asks: &SceneAsks,
  ) {
    xrf_profiler::scope!("finish view");

    self
      .features
      .lights
      .write_lights(&mut *encoder, &scene.lights, &scene.light_shadows, &asks.lights);
    scene.particles.fill(
      &self.shared.camera,
      self.shared.first_person,
      options,
      &mut self.features.particles,
    );
    self.features.particles.upload(device, &mut *encoder);
  }

  /// Prepares the window pass after [`Self::finish_prepare`] into `output` at its layout's `scale`, keeping the
  /// engine's bloom where distortion may blur it.
  pub(crate) fn finish_present(
    &mut self,
    scene: &LevelScene,
    textures: &TextureCache,
    options: &RenderViewOptions,
    output: (RenderRect, f32),
  ) {
    let distortion: ScreenTiles = self.get_distortion_tiles(options);
    let is_blurring: bool = !distortion.is_empty() && self.is_distortion_blurring(scene, options, textures);

    self.features.bloom.keep_for_distortion(is_blurring);
    self.prepare_present(options, output, self.shared.resolve.noise_frame, distortion);
  }

  /// What every other unit reads of the frame's exposure and resolve, prepared before any of them, which the view's frame
  /// holds: the exposure, whose scale the resolve carries its history by and whose metering the present shows the frame
  /// by, then the resolve.
  fn decide(&mut self, frame: &ViewPrepare<'_>, now: Instant) {
    let options: &RenderViewOptions = frame.options;
    let is_striking: bool = frame.lighting.thunderbolt.is_some();
    let exposure: ExposureDecisions = self.features.exposure.prepare(frame.queue, options, is_striking, now);

    self.shared.exposure = exposure;
    self.shared.display = DisplayMode::of(options).get_display(&options.features.grading, &exposure.metering);
    self.shared.resolve = self.features.resolve.prepare(
      frame,
      now,
      self.targets.as_ref().map(|targets| (targets.width, targets.height)),
      exposure.pre_exposure,
    );
  }

  /// Ends a frame that was submitted: the cuts it drew after are drawn where its caches drew whole and its histories
  /// owed no frames, what it owed after a settled cut audited, then what every unit copied out is asked for and every
  /// history it wrote becomes the one the next frame keeps.
  pub(crate) fn end_frame(&mut self) {
    let warm_up_frames: u32 = self
      .features
      .list_mut()
      .into_iter()
      .chain(self.stages.list_mut())
      .map(|unit| unit.count_warm_up_frames())
      .max()
      .unwrap_or(0);

    self.settle.land(self.features.shadow_culls.is_whole(), warm_up_frames);
    self.audit.audit(
      self.settle,
      self.features.shadow_culls.get_refused(),
      warm_up_frames,
      Instant::now(),
    );

    for feature in self.features.list_mut().into_iter().chain(self.stages.list_mut()) {
      feature.end_frame();
    }

    if let Some(targets) = &mut self.targets {
      targets.end_frame();
    }
  }

  /// Readies a frame for its graph, none before the view's targets are made: a pick's camera narrowed to the texel
  /// picked and the readback it is copied into while one is free, and the depth the next frame's occlusion tests.
  pub(crate) fn begin_frame(
    &mut self,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    pick: Option<ViewPick<'_>>,
  ) -> Option<ReadiedFrame> {
    if self.targets.is_none() || !self.features.statics.is_ready() {
      return None;
    }

    let pick_slot: Option<usize> =
      pick.and_then(|pick| self.features.pick.ready(device, encoder, pick.camera, pick.view_layout));

    self.features.statics.begin_frame();

    Some(ReadiedFrame {
      pick_slot,
      is_pick_through: pick.is_some_and(|pick| pick.is_through),
      is_scene_recorder: false,
    })
  }

  /// Declares the frame `begin_frame` readied into the frame's graph, in the encode groups the frame is recorded in: the
  /// scene (culled and drawn into the G-buffer, the drawable kinds
  /// readied and drawn), its shadows (the cascades, the rain shadow map, the level's surface and the lamps' faces), its
  /// lighting with the reflections and the water, and what blends over it and resolves it; the pick last. Which passes
  /// run is decided by the units; each reads the view, which recording leaves as it is. The present pass reads what it
  /// leaves.
  pub(crate) fn record<'a>(
    &'a self,
    scene: &'a LevelScene,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    passes: LevelPasses<'a>,
    view: &'a ViewBinding,
    textures: &'a wgpu::BindGroup,
    frame: &ReadiedFrame,
  ) -> Option<SceneOutput> {
    xrf_profiler::scope!("declare");

    let targets: &'a ViewTargets = self.targets.as_ref()?;
    let uses: ViewTargetUses = ViewTargetUses {
      is_occluded: self.stages.lighting.is_occluded(),
      is_hazed: self.features.sky.is_hazing(),
      is_engine_bloomed: self.features.bloom.is_engine_built(),
      is_specular_split: self.shared.lighting.is_light_anchored(),
    };
    let handles: ViewTargetHandles =
      ViewTargetHandles::import(&mut *graph, &mut *bindings, targets, uses, &passes.stand_ins.flat);
    let statics: StaticSceneHandles = self.features.statics.import(
      GraphDeclaration::new(graph, bindings, runtime),
      &scene.statics,
      self.features.wind.get_uniform(),
    )?;
    let mut record: ViewRecord<'a> = ViewRecord {
      passes,
      view,
      textures,
      handles,
      statics,
      cull: self.features.statics.get_cull(),
      shadow_culls: self.features.shadow_culls.import(&mut *graph, &mut *bindings),
      lit: self.import_lighting(GraphDeclaration::new(graph, bindings, runtime), passes),
      sky: self.features.sky.import(&mut *graph, &mut *bindings, passes),
      untraced: bindings.import_view(
        &mut *graph,
        "reflections none",
        passes.tracing.reflections.get_untraced(),
      ),
    };

    graph.begin_group("scene");

    // The sky settles the light's levels, so what it lights reads them of this frame's sky.
    record.lit.lighting = self
      .features
      .sky
      .add_irradiance_pass(GraphDeclaration::new(graph, bindings, runtime), record);

    let drawn: SceneRecorded<'a> = self.record_scene(scene, GraphDeclaration::new(graph, bindings, runtime), record);

    graph.begin_group("shadows");

    let shadowed: ShadowsRecorded = self.record_shadows(
      scene,
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      &drawn.kinds,
      frame,
    );

    graph.begin_group("lighting");

    // The rings the refractive drops leave where they land, while the puddles or the refractive water ripple by them.
    let is_rippled: bool = self.features.wet.has_puddles() || self.features.water.is_refractive();
    let rings: GraphTexture = is_rippled
      .then(|| {
        self.features.rain.add_rings(
          GraphDeclaration::new(graph, bindings, runtime),
          record,
          RainShadowMaps::of(&shadowed),
        )
      })
      .flatten()
      .unwrap_or(handles.nothing);
    let wet: WetTargets =
      self
        .features
        .wet
        .add_passes(GraphDeclaration::new(graph, bindings, runtime), record, shadowed, rings);
    let mut output: SceneOutput = SceneOutput {
      targets: handles,
      scene: handles.scene,
      shown: handles.scene,
      present: runtime.push_uniform(self.features.present.get_uniform()),
      lighting: record.lit.lighting,
      indirect_light: handles.nothing,
      reflections: record.untraced,
      reflection_ends: handles.nothing,
      bloom: handles.bloom[0],
      marks: handles.nothing,
    };

    let lit: LightingRecorded = self.record_lighting(
      scene,
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      &drawn,
      wet,
      rings,
    );

    graph.begin_group("post");

    self.record_post(
      scene,
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      lit,
      shadowed,
      &mut output,
    );

    if let Some(marks) = self.features.helpers.add_marks_pass(
      &mut *graph,
      HelperMarksPass {
        gbuffer: &passes.scene.gbuffer,
        view,
        textures: record.textures,
        scene: &statics,
        handles,
      },
    ) {
      output.marks = marks;
    }

    if let Some(slot) = frame.pick_slot {
      self.features.pick.add_passes(
        &mut *graph,
        &mut *bindings,
        PickPass {
          gbuffer: &passes.scene.gbuffer,
          helper_pick: &passes.scene.helper_pick,
          textures: record.textures,
          scene: &statics,
          helpers: self.features.helpers.get_draws(),
          slot,
          is_through: frame.is_pick_through,
        },
      );
    }

    Some(output)
  }
}
