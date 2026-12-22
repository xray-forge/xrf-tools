use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::{HashMap, HashSet};
use xrf_renderer_contract::{
  AmbientGust, LevelPart, LevelParts, RenderGrassBender, RenderLevelSource, RenderSceneFeedback, RenderSceneFrame,
  RenderSceneId, RenderSceneUpdate, RenderStreamingProgress, RenderViewSequenceCapture, RenderViewportId,
};
use xrf_streaming::{LoadHandle, LoadWorkers, StreamingPriority};

use crate::contract::level::world_level_findings::WorldLevelFindings;
use crate::contract::level::world_model_pose::WorldModelPose;
use crate::contract::level::world_surface_geometry::WorldSurfaceGeometry;
use crate::contract::sound::report::world_sound_report::WorldSoundReport;
use crate::contract::sound::world_music_command::WorldMusicCommand;
use crate::contract::weather::world_ambient_report::WorldAmbientReport;
use crate::contract::world_toggles::WorldToggles;
use crate::host::object::world_object_model::WorldObjectModel;
use crate::host::object::world_object_provider::WorldObjectProvider;
use crate::host::sound::world_one_shot_sounds::WorldOneShotSounds;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::level::ambient::started_effect::StartedEffect;
use crate::level::animation::level_animation::LevelAnimation;
use crate::level::effects::effect_clocks::EffectClocks;
use crate::level::effects::effects_frame::EffectsFrame;
use crate::level::effects::level_effects::LevelEffects;
use crate::level::effects::socket_places::SocketPlaces;
use crate::level::engine_clock::EngineClock;
use crate::level::grass::grass_view::GrassView;
use crate::level::grass::level_grass_benders::LevelGrassBenders;
use crate::level::level_clock::LevelClock;
use crate::level::level_clock_time::LevelClockTime;
use crate::level::level_update_context::LevelUpdateContext;
use crate::level::loading::loader_slot::LoaderSlot;
use crate::level::streaming::level_streaming::LevelStreaming;
use crate::sound::level::effect_sound::EffectSound;
use crate::sound::level::level_sound::LevelSound;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::sound::weather::rain_frame::RainFrame;

/// A level as the world plays it, shared by every viewport showing it: its streaming, animation, effects, weather,
/// sound, and what bends its grass. Every load it reads goes under its own handle, which sets how soon they run and
/// drops those not started once the level goes.
///
/// It owns the level's clock ([`LevelClock`]), begun at its first frame (`RenderSceneFrame::opened`) and held by its
/// driver's pauses (`RenderSceneFrame::level_time`) so effects, sound and picture keep one time from the preload on, and
/// the `EngineClock` its effects and particles step by. Its sound starts once the scene stands ready, as the game starts
/// a level's sound after loading; a sequence is heard either way, starting its schedules afresh, and what plays at its
/// end plays on.
pub(crate) struct WorldLevel {
  streaming: LevelStreaming,
  animation: LevelAnimation,
  effects: LevelEffects,
  weather: LoaderSlot<Arc<WorldLevelWeather>>,
  sound: LevelSound,
  grass_benders: LevelGrassBenders,
  clock: LevelClock,
  /// The engine's clock its effects and its scene's particles step by, which never jumps as the level's clock may.
  engine_clock: EngineClock,
  /// Whether the level's scene has been ready, as it told the world.
  has_been_ready: bool,
  /// What a reload took out of the scene, posted ahead of the next frame's own.
  queued: Vec<RenderSceneUpdate>,
  /// The workers its loads go under its handle through.
  workers: LoadWorkers,
  handle: LoadHandle,
}

impl WorldLevel {
  /// Starts reading the level from `source` under a handle of its own within `workers`' one, its loads at `priority`
  /// from the first.
  pub(crate) fn start(source: Arc<dyn WorldLevelSource>, workers: &LoadWorkers, priority: StreamingPriority) -> Self {
    let handle: LoadHandle = workers.create_handle();
    let workers: LoadWorkers = workers.with_handle(&handle);

    handle.set_priority(priority);

    Self {
      effects: LevelEffects::start(&source, &workers),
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

  /// Runs its loads at `priority` against other levels' from the next one handed to the pool.
  pub(crate) fn set_priority(&self, priority: StreamingPriority) {
    self.handle.set_priority(priority);
  }

  /// Reads what every weather of the level plays with on the workers.
  fn read_weather(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderSlot<Arc<WorldLevelWeather>> {
    let source: Arc<dyn WorldLevelSource> = Arc::clone(source);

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

  pub(crate) fn get_source(&self) -> &Arc<dyn WorldLevelSource> {
    self.streaming.get_source()
  }

  /// What every weather of the level plays with, once read; none while it is read, again on a reload too, or where it
  /// cannot be.
  pub(crate) fn get_weather(&mut self) -> Option<&Arc<WorldLevelWeather>> {
    self.weather.poll()
  }

  /// Plays on from `source`, a next source of the same level, reading again what `reload` names from it: what that
  /// replaces leaves the scene with the next frame's posts, and everything else stays as it is drawn. The clock runs
  /// on.
  pub(crate) fn reload(&mut self, source: Arc<dyn WorldLevelSource>, reload: LevelParts) {
    let workers: &LoadWorkers = &self.workers;

    // The camera's hemi estimator traces the collision form the particles collide with, so it is read again with them.
    if reload.contains(LevelPart::Particles) {
      self.effects.reload(&mut self.queued, &source, workers);
      self.effects.reload_hemi(&source, workers);
    }

    if reload.contains(LevelPart::Weather) {
      self.weather = Self::read_weather(&source, workers);
    }

    self.effects.follow_motions(&source, reload);

    // The zones are the spawn's.
    if reload.contains(LevelPart::Spawn) {
      self.effects.reload_zones(&source, workers);
    }

    // The level's sounds name their level objects by helper index, so new helpers mean reading the sounds again.
    if reload.contains(LevelPart::Helpers) {
      self.sound.reload(&source, workers);
    }

    self
      .streaming
      .follow(&mut self.queued, &mut self.animation, source, reload, workers);
  }

  /// Places what `provider` returns instead of the level's spawn; current objects go with the next posts.
  pub(crate) fn set_provider(&mut self, provider: Arc<dyn WorldObjectProvider>) {
    self
      .streaming
      .set_provider(&mut self.queued, &mut self.animation, provider);
  }

  /// Reads `models` ahead of the objects that will stand as them, an animated one's skeleton too
  /// (`World::preload_models`).
  pub(crate) fn preload_models(&mut self, models: &[WorldObjectModel]) {
    self.streaming.preload_models(models);

    for model in models.iter().filter(|model| model.is_animated) {
      self
        .animation
        .preload_skeleton(self.streaming.get_source(), &model.visual);
    }
  }

  pub(crate) fn set_pose(&mut self, pose: &WorldModelPose) {
    self.animation.set_pose(pose);
  }

  /// Plays an ambient effect on the next frame, ending the one playing, without waiting.
  pub(crate) fn play_ambient_now(&mut self) {
    self.effects.play_ambient_now();
  }

  /// Where the weather's ambient effects stand, none until the particles are read.
  pub(crate) fn report_ambient(&self) -> Option<WorldAmbientReport> {
    self.effects.report_ambient()
  }

  /// Whether everything it opens with was resident at least once, as its scene told.
  pub(crate) fn has_been_ready(&self) -> bool {
    self.has_been_ready
  }

  /// Takes what the level's scene told of the last frame, whether or not a viewport drives it now: the sectors and the
  /// spawned models it could not take in of the posts before, the effects it finished, whether it was ready, and
  /// whether its skeletons are drawn; whether it was evicted is the world's to read.
  pub(crate) fn take_feedback(
    &mut self,
    RenderSceneFeedback {
      sector_failures,
      model_failures,
      finished_effects,
      has_been_ready,
      is_skeleton_drawn,
      is_evicted: _,
    }: RenderSceneFeedback,
  ) {
    self
      .streaming
      .take_failures(&mut self.animation, sector_failures, model_failures);
    self.effects.note_finished(finished_effects);
    self.has_been_ready |= has_been_ready;
    self.animation.set_skeleton_drawn(is_skeleton_drawn);
  }

  /// The level's scene frame at `now` on the frames' clock, as its driving viewport gives it: its host's objects are
  /// read at `now`, and everything living in it runs by the level's clock, which holds as `played`, the time its
  /// driver's world plays at, does, and stands at `now` while a viewport draws a sequence of it. The first such frame
  /// opens the place its sound plays; the sound plays on as `sound` gives it, once the scene stands ready or a sequence
  /// draws it, its schedules by the level's clock and its audio by the frames'.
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
    let is_detector_hidden_lit: bool = context.toggles.is_spawned_detector_hidden;
    let is_covered: bool = context.is_covered;

    self.streaming.set_shown(true);
    self.streaming.set_covered(is_covered);
    self.streaming.stream(
      &mut updates,
      &mut self.animation,
      now,
      self.engine_clock.get_step(),
      context.toggles.get_spawn_filter(),
    );
    self
      .animation
      .pose(&mut updates, self.streaming.get_source(), self.engine_clock.get_step());

    let mut places: SocketPlaces<'_> = SocketPlaces {
      objects: self.streaming.get_objects(),
      animation: &mut self.animation,
      source: self.streaming.get_source(),
      camera: context.camera,
    };

    self.effects.play_sockets(
      &mut updates,
      context.options,
      self.streaming.get_objects().list_sockets(),
      &mut places,
    );

    // A sequence's first frame starts the ambient effects afresh, as it starts the sound's schedules.
    if sound.sequence == Some(RenderViewSequenceCapture::Starting) {
      self.effects.restart_ambient(&mut updates);
    }

    let mut effects: EffectsFrame = self.effects.advance(
      &mut updates,
      EffectClocks {
        level: clock.level,
        engine,
      },
      context,
      self.streaming.list_light_campfires(),
      self.streaming.list_light_motions(),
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
      ..*sound
    };

    // The audio's mixer runs on through a pause, so the sound hears how far the frames have run past the level's clock.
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
      source: Arc::clone(self.streaming.get_source()) as Arc<dyn RenderLevelSource>,
      workers: self.workers.clone(),
      opened: clock.opened,
      level_time: clock.level,
      engine_time: engine,
      driver: Some(driver),
      is_released: false,
      updates,
      streaming: self.get_progress(),
      skeleton_segments: self.animation.list_segments(),
      gust: effects.gust,
      campfire_shares: effects.campfire_shares,
      slow_zones: effects.slow_zones,
      is_detector_hidden_lit,
      motions: effects.motions,
      camera_hemi: effects.camera_hemi,
      // The level objects whose sounds play at this frame, by the ids their helpers carry, ascending.
      sounding: self.sound.list_sounding(),
      grass_benders,
      is_covered,
    }
  }

  /// The frame of the level's scene `scene` at `now` while it is resident and no viewport shows it: its parts stream
  /// in, its spawn filtered by `toggles`, and its particles are placed, so it stands loaded once shown; its host's
  /// objects stand as they were and nothing in it plays, a sound that played falls silent where it stands, and a level
  /// no viewport has shown opens no sound. Its clock runs from its first frame either way, and on once shown.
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
      now,
      self.engine_clock.get_step(),
      toggles.get_spawn_filter(),
    );
    self.animation.take_skeletons();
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
      source: Arc::clone(self.streaming.get_source()) as Arc<dyn RenderLevelSource>,
      workers: self.workers.clone(),
      opened: clock.opened,
      level_time: clock.level,
      engine_time: engine,
      driver: None,
      is_released: false,
      updates,
      streaming: self.get_progress(),
      skeleton_segments: self.animation.list_segments(),
      gust: AmbientGust::default(),
      campfire_shares: HashMap::new(),
      slow_zones: HashSet::new(),
      is_detector_hidden_lit: toggles.is_spawned_detector_hidden,
      motions: HashMap::new(),
      camera_hemi: None,
      sounding: Vec::new(),
      grass_benders: Vec::new(),
      is_covered: false,
    }
  }

  /// Opens host one-shot sounds for the level, reading through its current source.
  pub(crate) fn open_one_shot_sounds(&self) -> WorldOneShotSounds {
    self.sound.open_one_shot_sounds(self.get_source())
  }

  /// Does what a viewer asks of the level's music, answering whether it could.
  pub(crate) fn command_music(&mut self, command: &WorldMusicCommand) -> bool {
    self.sound.command_music(command)
  }

  /// Whether the host opened an outlet for the level's sound.
  pub(crate) fn has_sound(&self) -> bool {
    self.sound.has_outlet()
  }

  /// What the level's sound plays as the world schedules it.
  pub(crate) fn report_sound(&mut self) -> WorldSoundReport {
    let weather: Option<Arc<WorldLevelWeather>> = self.weather.poll().cloned();

    self.sound.report(weather.as_deref())
  }

  /// How far the level is streamed into its scene, its particles read among its parts.
  fn get_progress(&self) -> RenderStreamingProgress {
    let streamed: RenderStreamingProgress = self.streaming.get_progress();

    RenderStreamingProgress {
      done: streamed.done.with_if(LevelPart::Particles, self.effects.is_read()),
      skeletons: self.animation.count_pending_skeletons(),
      ..streamed
    }
  }

  pub(crate) fn measure_surfaces(&self) -> Vec<WorldSurfaceGeometry> {
    self.streaming.measure_surfaces()
  }

  pub(crate) fn describe_findings(&self) -> WorldLevelFindings {
    self.streaming.describe_findings()
  }
}
