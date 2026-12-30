use std::sync::Arc;
use std::time::Instant;

use xrf_renderer_contract::{
  RenderAssetSource, RenderLevelWeather, RenderLighting, RenderRect, RenderViewOptions, WeatherTextureKind,
};
use xrf_renderer_core::{FrameEncoder, GraphDeclaration, GraphTexture};

use crate::feature::effects::rain::shadow::rain_shadow_maps::RainShadowMaps;
use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::present::display::display_mode::DisplayMode;
use crate::feature::lighting::lights::asks::light_asks::LightAsks;
use crate::feature::page::helper_marks_pass::HelperMarksPass;
use crate::feature::page::pick_pass::PickPass;
use crate::feature::scene::statics::static_scene_handles::StaticSceneHandles;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::view::frame_lighting::lighting_frame::LightingFrame;
use crate::feature::view::level_passes::LevelPasses;
use crate::feature::view::record::shadows_recorded::ShadowsRecorded;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::view::view_frame::ViewFrame;
use crate::feature::view::view_prepare::ViewPrepare;
use crate::feature::weather::wet::wet_targets::WetTargets;
use crate::frame::level_time::LevelTime;
use crate::frame::targets::screen_tiles::ScreenTiles;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::frame::targets::view_target_uses::ViewTargetUses;
use crate::frame::targets::view_targets::ViewTargets;
use crate::frame::timing::frame_clock::FrameClock;
use crate::frame::view_time::ViewTime;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_prepare::LevelPrepare;
use crate::scene::level::level_scene::LevelScene;
use crate::scene::texture::texture_cache::TextureCache;
use crate::scene::texture::weather_texture_cache::WeatherTextureCache;
use crate::view::record::lighting_recorded::LightingRecorded;
use crate::view::record::readied_frame::ReadiedFrame;
use crate::view::record::scene_output::SceneOutput;
use crate::view::record::scene_recorded::SceneRecorded;
use crate::view::render_scene::RenderScene;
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

/// Scene as drawn by one viewport: its frame values (`ViewFrame`), targets and units, which keep their own state
/// between frames.
///
/// The scene (`RenderScene`) is shared by all its views and passed in. The view prepares its frame from the scene and
/// records it into the frame's graph.
pub(crate) struct SceneView {
  /// Values every unit reads this frame.
  shared: ViewFrame,
  /// G-buffer, depth, light and scene targets, once the size is known.
  targets: Option<ViewTargets>,
  /// Whether this frame's prepare recreated the targets at a new size, leaving resources of the old size unused.
  is_resized: bool,
  /// Units shared between the parts of the frame.
  features: SceneFeatures,
  /// Units that draw in one part of the frame, by part.
  stages: ViewStages,
  /// Clock of the frames: the scene's, or a fixed step per frame.
  clock: FrameClock,
  /// Level time of the last frame, from which units step; `None` before the first frame and after a motion restart.
  last_time: Option<LevelTime>,
  /// Level time the frames are held at; `None` to follow the level's own.
  held_time: Option<LevelTime>,
  /// Progress of settling after the camera's cuts.
  settle: ViewSettle,
  /// Number of lighting cuts as of the last frame (`RenderViewFrame::lighting_cuts`).
  lighting_cuts: u64,
  /// Log of work owed again after the latest cut settled.
  audit: ViewAudit,
  /// Fade to black of this frame, while the camera's host covers a jump (`CameraFrame::fade`).
  fade: f32,
}

impl SceneView {
  /// Creates a view that has drawn nothing yet.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue, view_layout: &wgpu::BindGroupLayout) -> Self {
    xrf_profiler::scope!("new view");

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

  /// Takes over the size-bound GPU resources of `last`, which showed another scene, and none of what it drew.
  pub(crate) fn reuse_resources(&mut self, last: Self) {
    xrf_profiler::scope!("reuse view resources");

    self.targets = last.targets;

    if let Some(targets) = &mut self.targets {
      targets.invalidate_previous();
    }

    self.features.reuse_resources(last.features);
    self.stages.reuse_resources(last.stages);
  }

  /// Requests the textures the weather draws with: rain, bolts, flares and sky.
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

    // All bolt textures are held while the weather has bolts, so they are ready for a strike.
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
      // The irradiance cubes light the hemisphere even when the sky is not drawn.
      for reference in lighting.sky.environments.iter().flatten() {
        weather_textures.request(reference, WeatherTextureKind::Cube, &assets);
      }
    }
  }

  /// Sizes the targets to the viewport and prepares every unit in dependency order: the resolve, the weather and sky,
  /// the lighting, the scene, the view's own units, then the lighting's stage.
  ///
  /// Returns the lights the view asks for, which the scene settles for all views before `finish_prepare`.
  pub(crate) fn prepare(
    &mut self,
    scene: &LevelScene,
    encoder: &mut FrameEncoder,
    frame: &ViewPrepare<'_>,
  ) -> LightAsks {
    xrf_profiler::scope!("prepare view");

    let (width, height) = frame.drawn;

    self.is_resized = !self.targets.as_ref().is_some_and(|it| it.is_sized(width, height));

    if self.is_resized {
      xrf_profiler::scope!("create view targets");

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

    lights
  }

  /// Returns whether this frame's [`Self::prepare`] recreated the targets at a new size.
  pub(crate) fn is_resized(&self) -> bool {
    self.is_resized
  }

  /// Writes the lights and fills the particle quads after the scene settled all views' requests
  /// (`RenderScene::settle`); [`Self::finish_present`] follows.
  pub(crate) fn finish_prepare(
    &mut self,
    RenderScene { level, light_shadows }: &RenderScene,
    device: &wgpu::Device,
    encoder: &mut FrameEncoder,
    options: &RenderViewOptions,
    asks: &LightAsks,
  ) {
    xrf_profiler::scope!("finish view");

    self
      .features
      .lights
      .write_lights(&mut *encoder, &level.lights, light_shadows, asks);
    self
      .features
      .particles
      .fill(&level.particles, &self.shared.camera, self.shared.first_person, options);
    self.features.particles.upload(device, &mut *encoder);
  }

  /// Prepares the layers the surfaces, the particles and the rain blend in, and the present pass, after
  /// [`Self::finish_prepare`], into `output` at its layout's `scale`, keeping the engine's bloom where distortion may
  /// blur it.
  pub(crate) fn finish_present(
    &mut self,
    scene: &LevelScene,
    textures: &TextureCache,
    options: &RenderViewOptions,
    output: (RenderRect, f32),
  ) {
    let distortion: ScreenTiles = self.get_distortion_tiles(options);
    let is_blurring: bool = !distortion.is_empty() && self.is_distortion_blurring(scene, options, textures);

    self
      .features
      .display_blend
      .prepare(options.is_scene_linear(), self.get_blended_tiles(options));
    self.features.bloom.keep_for_distortion(is_blurring);

    // Camera effects and refractive streaks are drawn over the sharpened image, and are not sharpened themselves.
    if !self.stages.image.is_drawn_over_resolved() && !self.features.rain.is_refractive() {
      self.features.resolve.sharpen_in_present();
    }

    self.prepare_present(options, output, self.shared.resolve.noise_frame, distortion);
  }

  /// Prepares the exposure and then the resolve, which every other unit reads.
  ///
  /// The resolve scales its history by the exposure, and the present pass shows the frame by its metering.
  fn decide(&mut self, frame: &ViewPrepare<'_>, now: Instant) {
    xrf_profiler::scope!("prepare resolve");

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

  /// Ends a submitted frame: settles the cuts it drew, audits work owed after a settled cut, requests the readbacks,
  /// and makes the written histories the ones the next frame reads.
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

  /// Readies a frame for its graph: a pick's narrowed camera and free readback, and the depth the next frame's
  /// occlusion tests.
  ///
  /// Returns `None` before the targets exist.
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

  /// Declares the readied frame into the frame's graph, in its encode groups: the scene, its shadows, its lighting with
  /// reflections and water, the post passes, and last the pick.
  ///
  /// The units decide which passes run, and recording does not change the view. The present pass reads the returned
  /// output.
  pub(crate) fn record<'a>(
    &'a self,
    scene: &'a RenderScene,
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
      is_specular_split: self.shared.lighting.is_brdf_shared(),
    };
    let handles: ViewTargetHandles = ViewTargetHandles::import(
      &mut *graph,
      &mut *bindings,
      targets,
      uses,
      &passes.fallback_textures.color,
    );
    let statics: StaticSceneHandles = self.features.statics.import(
      GraphDeclaration::new(graph, bindings, runtime),
      &scene.level.statics,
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

    // The sky settles the light's levels first, so that what it lights reads this frame's sky.
    record.lit.lighting = self
      .features
      .sky
      .add_irradiance_pass(GraphDeclaration::new(graph, bindings, runtime), record);

    let drawn: SceneRecorded<'a> =
      self.record_scene(&scene.level, GraphDeclaration::new(graph, bindings, runtime), record);

    graph.begin_group("shadows");

    let shadowed: ShadowsRecorded = self.record_shadows(
      scene,
      GraphDeclaration::new(graph, bindings, runtime),
      record,
      &drawn.kinds,
      frame,
    );

    graph.begin_group("lighting");

    // Rings left by refractive drops, drawn while puddles or refractive water ripple by them.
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
