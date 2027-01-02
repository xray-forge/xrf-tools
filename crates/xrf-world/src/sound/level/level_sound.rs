use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Duration;

use xrf_audio_scene::{AudioBus, AudioEngineProfile, AudioListener, AudioSceneFrame};
use xrf_collections::HashMap;
use xrf_engine_target::XrayEngine;
use xrf_math::glam::Vec3;
use xrf_renderer_contract::{CameraJumps, RenderSceneId, RenderViewSequenceCapture, RenderViewportId};
use xrf_streaming::LoadWorkers;

use crate::contract::sound::report::world_sound_finding::WorldSoundFinding;
use crate::contract::sound::report::world_sound_report::WorldSoundReport;
use crate::contract::sound::report::world_sound_voice_report::WorldSoundVoiceReport;
use crate::contract::sound::world_music_command::WorldMusicCommand;
use crate::contract::sound::world_sound_kind::WorldSoundKind;
use crate::host::sound::level::world_level_sounds::WorldLevelSounds;
use crate::host::sound::world_one_shot_sounds::WorldOneShotSounds;
use crate::host::sound::world_sound::WorldSound;
use crate::host::world_level_read::WorldLevelRead;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::host::world_scene_source::WorldSceneSource;
use crate::level::loading::loader_once::LoaderOnce;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::level::effect_sound::EffectSound;
use crate::sound::level::level_sound_outlet::LevelSoundOutlet;
use crate::sound::level::one_shot_request::OneShotRequest;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_frame_header::SoundFrameHeader;
use crate::sound::level::sound_time::SoundTime;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::sound::schedule::host_sounds::HostSounds;
use crate::sound::schedule::level_music::LevelMusic;
use crate::sound::schedule::static_sounds::StaticSounds;
use crate::sound::schedule::zone_sounds::ZoneSounds;
use crate::sound::schedule::zone_states::ZoneStates;
use crate::sound::weather::ambient_channels::AmbientChannels;
use crate::sound::weather::rain_sound::RainSound;

/// Sound of a level: its static sounds, music and zones, and the channels, rain, thunder and ambient effects of its
/// weather, and those its host lists.
///
/// Frames go to the host's audio at most sixty times a second. Schedules start at the first frame played. A sequence's
/// first frame restarts every schedule, so sequences from one time sound alike, and the live view plays on from where
/// the sequence ends ([`SoundTime`]).
///
/// While the host holds the sound, as a paused game does, schedules wait and playing sounds fall silent in place, then
/// continue (`pause_emitters`). Emitter times are sent on the frames' clock ([`SoundClock`]), which never stops.
pub(crate) struct LevelSound {
  pending: LoaderOnce<WorldLevelSounds>,
  /// Level's own sounds as read, kept to restart the schedules.
  read: Option<WorldLevelSounds>,
  /// Schedules of the level's own sounds, once read.
  level: Option<LevelSounds>,
  /// Whether the last frame belonged to a sequence.
  is_capturing_sequence: bool,
  channels: AmbientChannels,
  rain: RainSound,
  hosted: HostSounds,
  /// Emitter last started for each ambient effect, which the same effect replaces when it starts again.
  effects: HashMap<String, u64>,
  emitters: SoundEmitters,
  outlet: LevelSoundOutlet,
  /// Sound's time and the listener, as of the last frame.
  time: SoundTime,
  listener: AudioListener,
  /// Viewport the listener last followed, and the jumps of its camera then; `None` before the first frame.
  heard: Option<RenderViewportId>,
  heard_jumps: CameraJumps,
  is_audible: bool,
  game_time: u32,
  /// Emitters of the host one-shot sounds that still play.
  one_shots: Vec<u64>,
  /// Requests of the one-shot sound players since the last frame.
  one_shot_requests: Receiver<OneShotRequest>,
  /// Sender given to each one-shot sound player.
  one_shot_queue: Sender<OneShotRequest>,
}

struct LevelSounds {
  engine: XrayEngine,
  statics: StaticSounds,
  music: LevelMusic,
  zones: ZoneSounds,
}

impl LevelSounds {
  /// Creates the schedules of the level's sounds, from their start.
  fn new(sounds: &WorldLevelSounds) -> Self {
    Self {
      engine: sounds.engine,
      statics: StaticSounds::new(sounds.statics.clone()),
      music: LevelMusic::new(sounds.music.clone(), sounds.engine),
      zones: ZoneSounds::new(sounds.zones.clone()),
    }
  }
}

impl LevelSound {
  pub(crate) fn start(source: &Arc<dyn WorldSceneSource>, workers: &LoadWorkers) -> Self {
    let (one_shot_queue, one_shot_requests) = mpsc::channel::<OneShotRequest>();

    Self {
      pending: Self::read_sounds(source, workers),
      read: None,
      level: None,
      is_capturing_sequence: false,
      channels: AmbientChannels::default(),
      rain: RainSound::default(),
      hosted: HostSounds::new(source, workers),
      effects: HashMap::new(),
      emitters: SoundEmitters::default(),
      outlet: LevelSoundOutlet::Unopened(workers.clone()),
      time: SoundTime::default(),
      listener: AudioListener::default(),
      heard: None,
      heard_jumps: CameraJumps::default(),
      is_audible: false,
      game_time: 0,
      one_shots: Vec::new(),
      one_shot_requests,
      one_shot_queue,
    }
  }

  /// Opens the sink of the level's sound from `source`, the level's current source, when a viewport first shows the
  /// level.
  pub(crate) fn open_outlet(&mut self, source: &Arc<dyn WorldSceneSource>) {
    self.outlet.open(source);
  }

  /// Opens a host one-shot sound player that reads from `source`; its sounds start on the frame after they are played.
  pub(crate) fn open_one_shot_sounds(&self, source: &Arc<dyn WorldSceneSource>) -> WorldOneShotSounds {
    WorldOneShotSounds::new(Arc::clone(source), self.one_shot_queue.clone())
  }

  /// Reads the level's own sounds again from `source`, a newer source of the same level whose spawn or helpers changed.
  ///
  /// Current sounds play on until then; every schedule then restarts, so emitters follow the new helpers.
  pub(crate) fn reload(&mut self, source: &Arc<dyn WorldSceneSource>, workers: &LoadWorkers) {
    // todo: Reopen the sink when the level's collision changes, so the acoustics' walls follow it. They stay as first
    // opened, since a new sink rebuilds Steam Audio's scene, which takes seconds on a large level.
    self.pending = Self::read_sounds(source, workers);
    self.hosted.reload(source);
  }

  /// Advances the sound to `clock` under `context`, starts `effect`'s sound if any, and sends the scene's frame when
  /// due.
  ///
  /// A frame is due on the audio's clock, which runs on while the host holds the level's.
  pub(crate) fn advance(
    &mut self,
    clock: SoundClock,
    weather: Option<&WorldLevelWeather>,
    context: &SoundUpdateContext<'_>,
    effect: Option<EffectSound<'_>>,
    zones: &mut dyn ZoneStates,
  ) {
    xrf_profiler::scope!("advance sound");

    if self.is_capturing_sequence && context.sequence.is_none() {
      self.time.resume(clock);
    } else {
      self.time.advance(clock);
    }

    let now: Duration = self.time.get_now();
    let delta: Duration = self.time.get_step();

    self.take_read(now);

    if context.sequence == Some(RenderViewSequenceCapture::Starting) {
      self.restart(now);
    }

    self.is_capturing_sequence = context.sequence.is_some();
    self.follow_listener(context, delta);
    // A held scene is not heard, and the report says so.
    self.is_audible = context.is_audible && !context.is_held;
    self.game_time = context.game_time;

    let engine: XrayEngine = self.get_engine(weather);

    if let Some(level) = &mut self.level {
      level
        .statics
        .update(&mut self.emitters, level.engine, context.game_time, now);
      level.music.update(&mut self.emitters, context.game_time, now);
      level.zones.update(&mut self.emitters, level.engine, zones, now);
    }

    if let Some(weather) = weather {
      if let Some(ambients) = context.ambients {
        self
          .channels
          .update(&mut self.emitters, weather, ambients, context.eye, now);
      }

      self.rain.update(
        &mut self.emitters,
        weather.rain_sound.as_ref(),
        engine,
        context.rain,
        delta,
        now,
      );
      self.thunder(weather, context, now);
    }

    if let Some(effect) = effect {
      self.play_effect(engine, effect, now);
    }

    self.hosted.update(&mut self.emitters, engine, context.hosted, now);
    self.take_one_shots(engine, now);
    self.emitters.retire(now);
    self.send(
      SoundFrameHeader {
        scene: context.scene,
        heard: context.toggles.get_heard_buses(),
        is_room_heard: context.is_room_heard,
        is_sequence: context.sequence.is_some(),
      },
      engine,
    );
  }

  /// Silences the scene while no viewport shows it, by sending one unheard frame once due and then nothing until a
  /// viewport hears it again.
  ///
  /// The schedules wait meanwhile.
  pub(crate) fn fall_silent(&mut self, clock: SoundClock, scene: RenderSceneId, weather: Option<&WorldLevelWeather>) {
    if !self.is_audible {
      return;
    }

    let engine: XrayEngine = self.get_engine(weather);

    self.time.advance(clock);
    self.is_audible = false;
    self.is_audible = !self.send(
      SoundFrameHeader {
        scene,
        heard: [true; AudioBus::COUNT],
        is_room_heard: false,
        is_sequence: false,
      },
      engine,
    );
  }

  /// Returns the engine whose rules the sounds follow: the level's, else its weather's, else vanilla while neither is
  /// read.
  fn get_engine(&self, weather: Option<&WorldLevelWeather>) -> XrayEngine {
    match (&self.level, weather) {
      (Some(level), _) => level.engine,
      (None, Some(weather)) => weather.engine,
      (None, None) => XrayEngine::Vanilla,
    }
  }

  /// Returns whether the host opened a sink for the scene's sound; false before a viewport first shows the level.
  pub(crate) fn has_outlet(&self) -> bool {
    self.outlet.is_open()
  }

  /// Reports the sounds as the world schedules them; the host's audio adds how each is heard.
  pub(crate) fn report(&self, weather: Option<&WorldLevelWeather>) -> WorldSoundReport {
    let listener: Vec3 = Vec3::from(self.listener.position);

    WorldSoundReport {
      is_audible: self.is_audible,
      listener: self.listener.position,
      game_time: self.game_time,
      voices: self
        .emitters
        .iter_playing(self.time.get_now())
        .map(|live| WorldSoundVoiceReport {
          id: live.emitter.id,
          sound: live.emitter.sound.to_string(),
          kind: live.kind,
          category: live.kind.get_category(),
          object: live.object,
          position: live.emitter.position,
          is_2d: live.emitter.is_2d,
          distance: (!live.emitter.is_2d).then(|| listener.distance(Vec3::from(live.emitter.position))),
          gain: None,
          occlusion: None,
          transmission: None,
          reverb_send: None,
          is_binaural: false,
          is_real: false,
          is_loading: false,
          restarts: 0,
        })
        .collect(),
      music: self
        .level
        .as_ref()
        .map(|level| level.music.report(&self.emitters, self.time.get_now())),
      ambient: self.channels.get_ambient().map(str::to_owned),
      channels: self.channels.report(weather, self.time.get_now()),
      findings: self.list_missing(weather),
      ..WorldSoundReport::default()
    }
  }

  /// Applies a music command at the last frame's time and returns whether it could; it cannot before the sounds are
  /// read.
  pub(crate) fn command_music(&mut self, command: &WorldMusicCommand) -> bool {
    self
      .level
      .as_mut()
      .is_some_and(|level| level.music.command(&mut self.emitters, command, self.time.get_now()))
  }

  /// Lists the helper ids of the level objects whose sounds played in the last frame, ascending and unique.
  pub(crate) fn list_sounding(&self) -> Vec<u32> {
    let mut objects: Vec<u32> = self
      .emitters
      .iter_playing(self.time.get_now())
      .filter_map(|live| live.object)
      .collect();

    objects.sort_unstable();
    objects.dedup();
    objects
  }

  /// Reads the level's own sounds from `source` on a worker; `None` when they cannot be read.
  fn read_sounds(source: &Arc<dyn WorldSceneSource>, workers: &LoadWorkers) -> LoaderOnce<WorldLevelSounds> {
    let reader: Arc<dyn WorldSceneSource> = Arc::clone(source);

    LoaderOnce::spawn(
      workers,
      "sounds",
      &source.launch_inputs(workers, WorldLevelRead::Sounds),
      move || {
        reader
          .read_sounds()
          .inspect_err(|error| log::warn!("The level's sounds cannot be played: {error}"))
          .ok()
      },
    )
  }

  /// Takes the level's sounds once read; sounds read again by a reload restart every schedule at `now`.
  fn take_read(&mut self, now: Duration) {
    if let Some(sounds) = self.pending.take() {
      log::info!(
        "Level sounds: {} static sounds, {} music tracks, {} zones",
        sounds.statics.len(),
        sounds.music.len(),
        sounds.zones.len()
      );

      let is_reread: bool = self.read.is_some();

      self.read = Some(sounds);

      if is_reread {
        self.restart(now);
      } else {
        self.level = self.read.as_ref().map(LevelSounds::new);
      }
    }
  }

  /// Restarts every schedule at `now` as on the first frame, and drops the playing sounds; a track chosen by hand plays
  /// again from its start.
  fn restart(&mut self, now: Duration) {
    let chosen: Option<String> = self
      .level
      .as_ref()
      .and_then(|level| level.music.get_chosen())
      .map(str::to_owned);

    self.level = self.read.as_ref().map(LevelSounds::new);
    self.channels = AmbientChannels::default();
    self.rain = RainSound::default();
    self.hosted.restart();
    self.effects.clear();
    self.one_shots.clear();
    self.emitters = SoundEmitters::default();

    if let Some(outlet) = self.outlet.get_mut() {
      outlet.restart();
    }

    if let (Some(level), Some(track)) = (&mut self.level, chosen) {
      level
        .music
        .command(&mut self.emitters, &WorldMusicCommand::Play { track }, now);
    }
  }

  /// Moves the listener to the context's camera, with its velocity since the last frame.
  ///
  /// The velocity is zero on the first frame, after a camera jump and after a change of viewport, so none causes a
  /// Doppler shift. The up vector is made square to the view, so a pitched camera still tells left from right; when
  /// looking straight along it, the last one is kept.
  fn follow_listener(&mut self, context: &SoundUpdateContext<'_>, delta: Duration) {
    let before: Vec3 = Vec3::from(self.listener.position);
    let seconds: f32 = delta.as_secs_f32();
    let is_jumped: bool =
      self.heard.replace(context.heard) != Some(context.heard) || context.jumps.find_since(&self.heard_jumps).is_some();

    self.heard_jumps = context.jumps;

    let velocity: Vec3 = if seconds > 0.0 && !is_jumped {
      (context.eye - before) / seconds
    } else {
      Vec3::ZERO
    };
    let forward: Vec3 = context.forward.normalize_or(Vec3::Z);
    let square = |up: Vec3| (up - forward * forward.dot(up)).try_normalize();
    let up: Vec3 = square(context.up)
      .or_else(|| square(Vec3::from(self.listener.up)))
      .or_else(|| square(Vec3::Z))
      .unwrap_or(Vec3::Y);

    self.listener = AudioListener {
      position: context.eye.to_array(),
      forward: forward.to_array(),
      up: up.to_array(),
      velocity: velocity.to_array(),
    };
  }

  /// Plays the sound of each strike, delayed by its distance and dated by how long before the frame it struck.
  fn thunder(&mut self, weather: &WorldLevelWeather, context: &SoundUpdateContext<'_>, now: Duration) {
    for strike in context.thunder {
      let Some(sound) = weather.thunder_sounds.get(&strike.bolt) else {
        continue;
      };
      let struck: Duration = now.saturating_sub(context.at.saturating_duration_since(strike.at));

      self.emitters.play(
        weather.engine,
        SoundPlay {
          range: Some(strike.get_range()),
          ..SoundPlay::new(
            sound,
            WorldSoundKind::Thunder,
            strike.position.to_array(),
            struck + strike.get_delay(),
          )
        },
      );
    }
  }

  /// Starts and stops host one-shot sounds at `now`, as requested since the last frame and in that order; missing files
  /// play nothing.
  fn take_one_shots(&mut self, engine: XrayEngine, now: Duration) {
    self.one_shots.retain(|id| self.emitters.is_playing(*id, now));

    for request in self.one_shot_requests.try_iter() {
      match request {
        OneShotRequest::Play { one_shot, sound } => {
          self.one_shots.extend(self.emitters.play(
            engine,
            SoundPlay {
              is_2d: one_shot.is_2d,
              volume: one_shot.volume,
              frequency: one_shot.frequency,
              ..SoundPlay::new(&sound, one_shot.kind, one_shot.position, now)
            },
          ));
        }
        OneShotRequest::StopAll => {
          for id in self.one_shots.drain(..) {
            self.emitters.stop(id);
          }
        }
      }
    }
  }

  /// Plays an ambient effect's own sound (`eff->sound.play_at_pos`), restarting it if it still plays.
  fn play_effect(&mut self, engine: XrayEngine, effect: EffectSound<'_>, now: Duration) {
    if let Some(previous) = self.effects.remove(effect.effect) {
      self.emitters.stop(previous);
    }

    let play: SoundPlay<'_> = SoundPlay::new(
      effect.sound,
      WorldSoundKind::AmbientEffect,
      effect.position.to_array(),
      now,
    );

    if let Some(id) = self.emitters.play(engine, play) {
      self.effects.insert(effect.effect.to_owned(), id);
    }
  }

  /// Sends the scene's frame under `header` when one is due on the audio's clock, and returns whether it was sent.
  ///
  /// Voices follow the rules of `engine`, a held scene is silent, and emitter times are on the audio's clock.
  fn send(&mut self, header: SoundFrameHeader, engine: XrayEngine) -> bool {
    let time: SoundTime = self.time;
    let clock: Duration = time.get_audio();
    let is_audible: bool = self.is_audible;
    let Some(outlet) = self.outlet.get_mut().filter(|outlet| outlet.is_due(clock)) else {
      return false;
    };
    let emitters: &mut SoundEmitters = &mut self.emitters;
    let listener: AudioListener = self.listener;

    outlet.send(clock, |frame| {
      let sound: &mut AudioSceneFrame = &mut frame.sound;

      sound.scene = header.scene.0;
      sound.time = clock;
      sound.profile = match engine {
        XrayEngine::Vanilla => AudioEngineProfile::Vanilla,
        XrayEngine::Extended => AudioEngineProfile::Extended,
      };
      sound.is_audible = is_audible;
      sound.is_room_heard = header.is_room_heard;
      sound.listener = listener;
      sound.heard = header.heard;
      emitters.fill(&mut sound.emitters, time.get_now());

      for emitter in &mut sound.emitters {
        time.place(emitter);
      }

      frame.is_sequence = header.is_sequence;
    });

    true
  }

  /// Lists the scene's sounds with missing files: static sounds, music, zones, the current ambient's channels, and
  /// rain.
  fn list_missing(&self, weather: Option<&WorldLevelWeather>) -> Vec<WorldSoundFinding> {
    let mut findings: Vec<WorldSoundFinding> = Vec::new();
    let mut check = |sound: &WorldSound, kind: WorldSoundKind| {
      if sound.info.is_none() {
        findings.push(WorldSoundFinding {
          sound: sound.reference.to_string(),
          kind: Some(kind),
          reason: String::from("The sound's file is missing or not a sound the engine loads"),
        });
      }
    };

    if let Some(level) = &self.level {
      for record in level.statics.iter_records() {
        check(&record.sound, WorldSoundKind::Static);
      }

      // Vanilla plays a track's halves when its stereo file is missing, so the halves are checked instead.
      for track in level.music.iter_tracks() {
        match &track.halves {
          Some(halves) if level.engine != XrayEngine::Extended => {
            for half in halves {
              check(half, WorldSoundKind::Music);
            }
          }
          _ => check(&track.stereo, WorldSoundKind::Music),
        }
      }

      for zone in level.zones.iter_records() {
        for sound in [&zone.idle, &zone.disabled].into_iter().flatten() {
          check(sound, zone.get_kind());
        }
      }
    }

    if let Some(weather) = weather {
      let channels = self
        .channels
        .get_ambient()
        .and_then(|name| weather.ambients.get(name))
        .into_iter()
        .flat_map(|ambient| &ambient.sound_channels)
        .filter_map(|name| weather.sound_channels.get(name))
        .flat_map(|channel| &channel.sounds);

      for sound in channels {
        check(sound, WorldSoundKind::Channel);
      }

      if let Some(sound) = &weather.rain_sound {
        check(sound, WorldSoundKind::Rain);
      }
    }

    // List a missing file once, however many sounds use it.
    findings.sort_by(|a, b| a.sound.cmp(&b.sound));
    findings.dedup_by(|a, b| a.sound == b.sound);
    findings
  }
}
