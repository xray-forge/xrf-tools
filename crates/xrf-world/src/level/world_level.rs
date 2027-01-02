use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_renderer_contract::{
  RenderAssetSource, RenderContentKind, RenderGrassBender, RenderSceneFeedback, RenderSceneFrame, RenderSceneId,
  RenderSceneUpdate, RenderStreamingProgress, RenderViewSequenceCapture, RenderViewportId,
};
use xrf_streaming::{LoadHandle, LoadWorkers, StreamingPriority};
use xrf_visual::EngineSpace;

use crate::contract::level::world_level_findings::WorldLevelFindings;
use crate::contract::level::world_model_pose::WorldModelPose;
use crate::contract::level::world_surface_geometry::WorldSurfaceGeometry;
use crate::contract::sound::report::world_sound_report::WorldSoundReport;
use crate::contract::sound::world_music_command::WorldMusicCommand;
use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::contract::world_toggles::WorldToggles;
use crate::host::object::world_object_light::WorldObjectLight;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::sound::world_one_shot_sounds::WorldOneShotSounds;
use crate::host::world_level_part::WorldLevelPart;
use crate::host::world_level_parts::WorldLevelParts;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::ambient::ambient_gust::AmbientGust;
use crate::level::ambient::grass_swing::GrassSwing;
use crate::level::ambient::started_effect::StartedEffect;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::effects::anchor_places::AnchorPlaces;
use crate::level::effects::effect_clocks::EffectClocks;
use crate::level::effects::effects_frame::EffectsFrame;
use crate::level::effects::level_effects::LevelEffects;
use crate::level::engine_clock::EngineClock;
use crate::level::grass::grass_view::GrassView;
use crate::level::grass::level_grass_benders::LevelGrassBenders;
use crate::level::level_clock::LevelClock;
use crate::level::level_clock_time::LevelClockTime;
use crate::level::level_update_context::LevelUpdateContext;
use crate::level::lights::level_lights::LevelLights;
use crate::level::loading::loader_slot::LoaderSlot;
use crate::level::streaming::level_streaming::LevelStreaming;
use crate::level::streaming::streaming_context::StreamingContext;
use crate::sound::level::effect_sound::EffectSound;
use crate::sound::level::level_sound::LevelSound;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::sound::schedule::hosted_sound::HostedSound;
use crate::sound::weather::rain_frame::RainFrame;

/// Level as the world plays it, shared by every viewport showing it: streaming, animation, effects, weather, sound and
/// grass benders.
///
/// Its loads run under one handle, which sets their priority and drops those not started when the level goes. It owns
/// the level's clock ([`LevelClock`]), which keeps effects, sound and picture on one time from the first frame on, and
/// the `EngineClock` for effects and particles.
///
/// Sound starts once the scene is ready, as the game starts a level's sound after loading. A sequence is heard
/// regardless; it restarts the sound schedules, and what plays at its end plays on.
pub(crate) struct WorldLevel {
  streaming: LevelStreaming,
  animation: LevelAnimation,
  effects: LevelEffects,
  weather: LoaderSlot<Arc<WorldLevelWeather>>,
  sound: LevelSound,
  grass_benders: LevelGrassBenders,
  lights: LevelLights,
  clock: LevelClock,
  /// Engine clock of the effects and particles, which never jumps as the level's clock may.
  engine_clock: EngineClock,
  /// Whether the level's scene has been ready, as the scene reported.
  has_been_ready: bool,
  /// Removals caused by a reload, posted before the next frame's own updates.
  queued: Vec<RenderSceneUpdate>,
  /// Workers that run the loads under the level's handle.
  workers: LoadWorkers,
  handle: LoadHandle,
}

impl WorldLevel {
  /// Starts reading the level from `source` at `priority`, under a new handle within that of `workers`.
  pub(crate) fn start(source: Arc<dyn WorldSceneSource>, workers: &LoadWorkers, priority: StreamingPriority) -> Self {
    let handle: LoadHandle = workers.create_handle();
    let workers: LoadWorkers = workers.with_handle(&handle);

    handle.set_priority(priority);

    Self {
      effects: LevelEffects::start(&source, &workers),
      lights: LevelLights::new(source.get_engine()),
      weather: Self::read_weather(&source, &workers),
      sound: LevelSound::start(&source, &workers),
      streaming: LevelStreaming::start(source, &workers),
      animation: LevelAnimation::new(&workers),
      grass_benders: LevelGrassBenders::new(),
      clock: LevelClock::default(),
      engine_clock: EngineClock::default(),
      has_been_ready: false,
      queued: Vec::new(),
      workers,
      handle,
    }
  }

  /// Sets the priority of the loads against those of other levels, from the next one handed to the pool.
  pub(crate) fn set_priority(&self, priority: StreamingPriority) {
    self.handle.set_priority(priority);
  }

  /// Reads the level's weather data on the workers.
  fn read_weather(source: &Arc<dyn WorldSceneSource>, workers: &LoadWorkers) -> LoaderSlot<Arc<WorldLevelWeather>> {
    let source: Arc<dyn WorldSceneSource> = Arc::clone(source);

    LoaderSlot::spawn(
      workers,
      "weather",
      &source.launch_inputs(workers, WorldLevelRead::Weather),
      move || {
        source
          .read_weather()
          .map(Arc::new)
          .inspect_err(|error| log::warn!("The level's weather cannot be played: {error}"))
          .ok()
      },
    )
  }

  pub(crate) fn get_source(&self) -> &Arc<dyn WorldSceneSource> {
    self.streaming.get_source()
  }

  /// Returns the level's weather data; `None` while it is read or reloaded, or if it cannot be.
  pub(crate) fn get_weather(&mut self) -> Option<&Arc<WorldLevelWeather>> {
    self.weather.poll()
  }

  /// Switches to `source`, a newer source of the same level, and reads again the parts `reload` names.
  ///
  /// Replaced parts leave the scene with the next frame's updates; everything else stays drawn, and the clock runs on.
  pub(crate) fn reload(&mut self, source: Arc<dyn WorldSceneSource>, reload: WorldLevelParts) {
    let workers: &LoadWorkers = &self.workers;

    self.lights.set_engine(source.get_engine());

    // The camera's hemi estimator traces the same collision form as the particles, so it is reloaded with them.
    if reload.contains(WorldLevelPart::Particles) {
      self.effects.reload(&source, workers);
      self.effects.reload_hemi(&source, workers);
    }

    if reload.contains(WorldLevelPart::Weather) {
      self.weather = Self::read_weather(&source, workers);
    }

    self.effects.follow_motions(&source, reload);

    // Zones come from the spawn.
    if reload.contains(WorldLevelPart::Spawn) {
      self.effects.reload_zones(&source, workers);
    }

    // Sounds refer to level objects by helper index, so new helpers need the sounds read again.
    if reload.contains(WorldLevelPart::Helpers) {
      self.sound.reload(&source, workers);
    }

    self
      .streaming
      .follow(&mut self.queued, &mut self.animation, source, reload, workers);
  }

  /// Places the objects of `provider` instead of the level's spawn; current objects are removed with the next updates.
  pub(crate) fn set_provider(&mut self, provider: Arc<dyn WorldObjectProvider>) {
    self
      .streaming
      .set_provider(&mut self.queued, &mut self.animation, provider);
  }

  /// Reads `models`, with the skeletons of animated ones, before the objects that use them arrive
  /// (`World::preload_models`).
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.streaming.preload_models(models);

    for model in models.iter().filter(|model| model.is_animated) {
      self
        .animation
        .preload_skeleton(self.streaming.get_source(), &model.visual);
    }
  }

  /// Reads `lights` before the objects that give them arrive (`World::preload_lights`).
  pub(crate) fn preload_lights(&mut self, lights: &[WorldObjectLight]) {
    self.streaming.preload_lights(lights);
  }

  pub(crate) fn set_pose(&mut self, pose: &WorldModelPose) {
    self.animation.set_pose(pose);
  }

  /// Plays an ambient effect on the next frame without waiting, ending the current one.
  pub(crate) fn play_ambient_now(&mut self) {
    self.effects.play_ambient_now();
  }

  /// Reports the weather's ambient effects; `None` until the particles are read.
  pub(crate) fn report_ambient(&self) -> Option<WorldAmbientReport> {
    self.effects.report_ambient()
  }

  /// Returns whether everything the level opens with was resident at least once, as its scene reported.
  pub(crate) fn has_been_ready(&self) -> bool {
    self.has_been_ready
  }

  /// Applies the scene's report on the last frame, whether or not a viewport drives the level now.
  ///
  /// It covers the sectors and models the scene refused, the models whose textures settled, readiness, and whether
  /// skeletons are drawn. The world itself reads whether the scene was evicted.
  pub(crate) fn take_feedback(
    &mut self,
    RenderSceneFeedback {
      sector_failures,
      model_failures,
      settled_models,
      has_been_ready,
      is_skeleton_drawn,
      is_evicted: _,
    }: RenderSceneFeedback,
  ) {
    self
      .streaming
      .take_failures(&mut self.animation, sector_failures, model_failures);
    self.streaming.settle_models(&settled_models);
    self.has_been_ready |= has_been_ready;
    self.streaming.set_opened(self.has_been_ready);
    self.animation.set_skeleton_drawn(is_skeleton_drawn);
  }

  /// Advances the level to the frame at `now` as its driving viewport asks, and returns the scene's updates.
  ///
  /// The host's objects are read at `now`. Everything else runs by the level's clock, which follows `played`, the
  /// driver's play time, or `now` while a viewport draws a sequence. The first such frame opens the sound sink. Sound
  /// plays once the scene is ready or a sequence is drawn, with its schedules on the level's clock and its audio on the
  /// frames' clock.
  pub(crate) fn advance(
    &mut self,
    now: Instant,
    played: Instant,
    context: LevelUpdateContext<'_>,
    sound: &SoundUpdateContext<'_>,
  ) -> RenderSceneFrame {
    let mut updates: Vec<RenderSceneUpdate> = std::mem::take(&mut self.queued);
    let driver: RenderViewportId = context.viewport;
    let clock: LevelClockTime = match sound.sequence {
      Some(_) => self.clock.play_sequence(now),
      None => self.clock.play(now, driver, played),
    };

    self.sound.open_outlet(self.streaming.get_source());

    let engine: Duration = self.engine_clock.advance(clock.level);
    let is_covered: bool = context.is_covered;

    self.streaming.set_shown(true);
    self.streaming.set_covered(is_covered);
    self.streaming.stream(
      &mut updates,
      &mut self.animation,
      StreamingContext {
        now,
        step: self.engine_clock.get_step(),
        hidden: context.toggles.get_spawn_filter(),
        camera: Some(context.camera),
      },
      &mut self.lights,
    );
    self
      .animation
      .pose(&mut updates, self.streaming.get_source(), self.engine_clock.get_step());

    let mut places: AnchorPlaces<'_> = AnchorPlaces {
      objects: self.streaming.get_objects().get_wanted(),
      animation: &mut self.animation,
      source: self.streaming.get_source(),
      camera: context.camera,
    };

    self.effects.release_replaced();
    self.effects.play_hosted(
      &mut updates,
      context.options,
      self.streaming.get_objects().list_effects(),
      &mut places,
      &mut self.lights,
      engine,
    );

    let hosted_sounds: Vec<HostedSound<'_>> = self
      .streaming
      .get_objects()
      .list_sounds()
      .iter()
      .filter_map(|sound| {
        Some(HostedSound {
          sound,
          position: EngineSpace::mirror(places.find(&sound.anchor)?.shown),
        })
      })
      .collect();

    // The first frame of a sequence restarts the ambient effects, as it does the sound schedules.
    if sound.sequence == Some(RenderViewSequenceCapture::Starting) {
      self.effects.restart_ambient();
    }

    let mut effects: EffectsFrame = self.effects.advance(
      &mut updates,
      EffectClocks {
        level: clock.level,
        engine,
      },
      context,
      &mut self.lights,
    );
    let grass_benders: Vec<RenderGrassBender> = if context.options.features.grass.bending.is_enabled {
      self.grass_benders.advance(
        &GrassView::new(&context.settings.grass, &context.camera),
        self.streaming.get_objects().list_grass(),
        self.engine_clock.get_step(),
      )
    } else {
      self.grass_benders.clear();

      Vec::new()
    };
    let weather: Option<Arc<WorldLevelWeather>> = self.weather.poll().cloned();
    let started: Option<StartedEffect> = effects.started_effect.take();
    let effect: Option<EffectSound<'_>> = started.as_ref().and_then(|started| {
      let sound = weather.as_deref()?.ambient_effects.get(&started.name)?.sound.as_ref()?;

      Some(EffectSound {
        effect: &started.name,
        sound,
        position: started.position,
      })
    });
    let sound_context: SoundUpdateContext<'_> = SoundUpdateContext {
      rain: RainFrame {
        hemi: effects.open_sky,
        ..sound.rain
      },
      hosted: &hosted_sounds,
      ..*sound
    };

    // The audio mixer runs on through a pause, so the sound needs the lead of the frames' clock over the level's.
    let sound_clock: SoundClock = SoundClock {
      level: clock.level,
      behind: clock.behind,
    };

    if self.has_been_ready || sound_context.sequence.is_some() {
      self.sound.advance(
        sound_clock,
        weather.as_deref(),
        &sound_context,
        effect,
        &mut self.effects,
      );
    }

    RenderSceneFrame {
      source: Arc::clone(self.streaming.get_source()) as Arc<dyn RenderAssetSource>,
      workers: self.workers.clone(),
      opened: clock.opened,
      level_time: clock.level,
      particle_time: engine,
      driver: Some(driver),
      is_released: false,
      updates,
      streaming: self.get_progress(),
      skeleton_segments: self.animation.list_segments(),
      grass_sway: GrassSwing::get_sways(effects.gust.strength),
      rain_gust: effects.gust.get_rain_speed(),
      light_states: effects.light_states,
      motion_positions: effects
        .motions
        .into_iter()
        .map(|(name, pose)| (name, EngineSpace::mirror(pose.transform.w_axis.truncate())))
        .collect(),
      camera_sky_visibility: effects.camera_hemi,
      // Helper ids of the level objects whose sounds play this frame, ascending.
      sounding: self.sound.list_sounding(),
      grass_benders,
      is_covered,
    }
  }

  /// Advances the level's `scene` to the frame at `now` while it is resident and no viewport shows it.
  ///
  /// Parts stream in, with the spawn filtered by `toggles`, and particles are placed, so the level is loaded when
  /// shown. Hosted objects stay as they were, nothing plays, and playing sounds fall silent in place. A level never
  /// shown opens no sound. The clock runs as usual.
  pub(crate) fn advance_resident(
    &mut self,
    now: Instant,
    scene: RenderSceneId,
    toggles: &WorldToggles,
  ) -> RenderSceneFrame {
    let mut updates: Vec<RenderSceneUpdate> = std::mem::take(&mut self.queued);
    let clock: LevelClockTime = self.clock.play_undriven(now);
    let engine: Duration = self.engine_clock.advance(clock.level);

    self.streaming.set_shown(false);
    self.streaming.set_covered(false);
    self.streaming.stream(
      &mut updates,
      &mut self.animation,
      StreamingContext {
        now,
        step: self.engine_clock.get_step(),
        hidden: toggles.get_spawn_filter(),
        camera: None,
      },
      &mut self.lights,
    );
    self.animation.take_skeletons();
    self.effects.release_replaced();
    self.effects.take_read(&mut updates);

    let weather: Option<Arc<WorldLevelWeather>> = self.weather.poll().cloned();

    self.sound.fall_silent(
      SoundClock {
        level: clock.level,
        behind: clock.behind,
      },
      scene,
      weather.as_deref(),
    );

    RenderSceneFrame {
      source: Arc::clone(self.streaming.get_source()) as Arc<dyn RenderAssetSource>,
      workers: self.workers.clone(),
      opened: clock.opened,
      level_time: clock.level,
      particle_time: engine,
      driver: None,
      is_released: false,
      updates,
      streaming: self.get_progress(),
      skeleton_segments: self.animation.list_segments(),
      grass_sway: GrassSwing::get_sways(AmbientGust::default().strength),
      rain_gust: 0.0,
      light_states: HashMap::new(),
      motion_positions: HashMap::new(),
      camera_sky_visibility: None,
      sounding: Vec::new(),
      grass_benders: Vec::new(),
      is_covered: false,
    }
  }

  /// Opens host one-shot sounds for the level, read through its current source.
  pub(crate) fn open_one_shot_sounds(&self) -> WorldOneShotSounds {
    self.sound.open_one_shot_sounds(self.get_source())
  }

  /// Applies a command to the level's music and returns whether it could.
  pub(crate) fn command_music(&mut self, command: &WorldMusicCommand) -> bool {
    self.sound.command_music(command)
  }

  /// Returns whether the host opened a sink for the level's sound.
  pub(crate) fn has_sound(&self) -> bool {
    self.sound.has_outlet()
  }

  /// Reports the sound the world has scheduled for the level.
  pub(crate) fn report_sound(&mut self) -> WorldSoundReport {
    let weather: Option<Arc<WorldLevelWeather>> = self.weather.poll().cloned();

    self.sound.report(weather.as_deref())
  }

  /// Returns the streaming progress of the level, with its particles among what is pending.
  fn get_progress(&self) -> RenderStreamingProgress {
    let mut progress: RenderStreamingProgress = self.streaming.get_progress();

    if !self.effects.is_read() {
      progress.pending.push(RenderContentKind::Particles);
    }

    progress.skeletons = self.animation.count_pending_skeletons();

    progress
  }

  pub(crate) fn measure_surfaces(&self) -> Vec<WorldSurfaceGeometry> {
    self.streaming.measure_surfaces()
  }

  pub(crate) fn describe_findings(&self) -> WorldLevelFindings {
    self.streaming.describe_findings()
  }
}
