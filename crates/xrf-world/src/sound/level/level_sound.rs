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
use crate::host::world_level_source::WorldLevelSource;
use crate::host::world_level_weather::WorldLevelWeather;
use crate::level::loading::loader_once::LoaderOnce;
use crate::sound::emitters::sound_emitters::SoundEmitters;
use crate::sound::emitters::sound_play::SoundPlay;
use crate::sound::level::effect_sound::EffectSound;
use crate::sound::level::level_sound_outlet::LevelSoundOutlet;
use crate::sound::level::queued_one_shot_sound::QueuedOneShotSound;
use crate::sound::level::sound_clock::SoundClock;
use crate::sound::level::sound_frame_header::SoundFrameHeader;
use crate::sound::level::sound_time::SoundTime;
use crate::sound::level::sound_update_context::SoundUpdateContext;
use crate::sound::schedule::level_music::LevelMusic;
use crate::sound::schedule::static_sounds::StaticSounds;
use crate::sound::schedule::zone_sounds::ZoneSounds;
use crate::sound::schedule::zone_states::ZoneStates;
use crate::sound::weather::ambient_channels::AmbientChannels;
use crate::sound::weather::rain_sound::RainSound;

/// A level's sound: its own static sounds, music and zones, and the weather's channels, rain,
/// thunder and ambient-effect sounds, sent to the host's audio at most sixty times a second.
///
/// Its schedules start at the first frame it plays. A sequence's first frame starts every schedule afresh, so sequences
/// from one time play alike; the live view then plays on from where the sequence leaves them, the level's clock alone
/// going back ([`SoundTime`]).
///
/// While its host holds it, as a paused game does, the level's clock stands still: schedules wait, and what plays falls
/// silent at the point it reached, going on from there once let go (`pause_emitters`). The audio hears the frames'
/// clock ([`SoundClock`]), on which every emitter's times are sent.
pub(crate) struct LevelSound {
  pending: LoaderOnce<WorldLevelSounds>,
  /// The level's own sounds as read, which a schedule starting afresh plays from again.
  read: Option<WorldLevelSounds>,
  /// The level's own sounds once read.
  level: Option<LevelSounds>,
  /// Whether the last frame was a sequence's.
  is_capturing_sequence: bool,
  channels: AmbientChannels,
  rain: RainSound,
  /// Each ambient effect's sound last played, which the same effect started again plays over.
  effects: HashMap<String, u64>,
  emitters: SoundEmitters,
  outlet: LevelSoundOutlet,
  /// The time it plays in, and the listener, as of the last frame.
  time: SoundTime,
  listener: AudioListener,
  /// The viewport the listener last followed, and its camera's jumps then; none before the first frame.
  heard: Option<RenderViewportId>,
  heard_jumps: CameraJumps,
  is_audible: bool,
  game_time: u32,
  /// Host one-shot sounds queued since the last frame, played at the host's clock.
  one_shots: Receiver<QueuedOneShotSound>,
  /// Sender host one-shot sounds are queued on, given to each one-shot sound player.
  one_shot_queue: Sender<QueuedOneShotSound>,
}

struct LevelSounds {
  engine: XrayEngine,
  statics: StaticSounds,
  music: LevelMusic,
  zones: ZoneSounds,
}

impl LevelSounds {
  /// The schedules of the level's sounds as read, from their start.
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
  pub(crate) fn start(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> Self {
    let (one_shot_queue, one_shots) = mpsc::channel::<QueuedOneShotSound>();

    Self {
      pending: Self::read_sounds(source, workers),
      read: None,
      level: None,
      is_capturing_sequence: false,
      channels: AmbientChannels::default(),
      rain: RainSound::default(),
      effects: HashMap::new(),
      emitters: SoundEmitters::default(),
      outlet: LevelSoundOutlet::Unopened(workers.clone()),
      time: SoundTime::default(),
      listener: AudioListener::default(),
      heard: None,
      heard_jumps: CameraJumps::default(),
      is_audible: false,
      game_time: 0,
      one_shots,
      one_shot_queue,
    }
  }

  /// Opens the place the level's sound plays from `source`, the level's current source, the first time a viewport
  /// shows the level.
  pub(crate) fn open_outlet(&mut self, source: &Arc<dyn WorldLevelSource>) {
    self.outlet.open(source);
  }

  /// Opens a host one-shot sound player whose sounds start the frame after playing, with sounds read from `source`.
  pub(crate) fn open_one_shot_sounds(&self, source: &Arc<dyn WorldLevelSource>) -> WorldOneShotSounds {
    WorldOneShotSounds::new(Arc::clone(source), self.one_shot_queue.clone())
  }

  /// Reads the level's own sounds again from `source`, a next source of the same level whose spawn or helpers changed.
  /// What plays meanwhile plays on; once read, every schedule starts afresh, so emitters follow the new helpers.
  pub(crate) fn reload(&mut self, source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) {
    // todo: Reopen the sink where the level's collision changed, so the acoustics' walls follow it; they stay as the
    // level opened, since a new sink builds Steam Audio's scene afresh, seconds on a large level.
    self.pending = Self::read_sounds(source, workers);
  }

  /// Plays on to `clock` as `context` gives the frame, starting `effect`'s sound if any, and sends the scene's frame
  /// when one is due on the audio's clock, which runs on while its host holds the level's.
  pub(crate) fn advance(
    &mut self,
    clock: SoundClock,
    weather: Option<&WorldLevelWeather>,
    context: &SoundUpdateContext<'_>,
    effect: Option<EffectSound<'_>>,
    zones: &mut dyn ZoneStates,
  ) {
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
    // Held, nothing is heard, as the report tells.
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

    self.play_one_shots(engine, now);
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

  /// Falls silent where it stands while no viewport hears its scene, as a level kept resident with none showing it:
  /// once a frame is due on the audio's clock, one goes unheard, and nothing more until a viewport hears it again. Its
  /// schedules stand still meanwhile.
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

  /// The engine its sounds play by: the level's, else its weather's, else vanilla's while neither is read.
  fn get_engine(&self, weather: Option<&WorldLevelWeather>) -> XrayEngine {
    match (&self.level, weather) {
      (Some(level), _) => level.engine,
      (None, Some(weather)) => weather.engine,
      (None, None) => XrayEngine::Vanilla,
    }
  }

  /// Whether the host opened a place for the scene's sound to play, so a sequence of it has sound to take; none before
  /// a viewport first shows the level.
  pub(crate) fn has_outlet(&self) -> bool {
    self.outlet.is_open()
  }

  /// What the scene plays as the world schedules it; the host's audio fills how each is heard.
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

  /// Does what a viewer asks of the music at the last frame's time, answering whether it could; none can before the
  /// level's sounds are read.
  pub(crate) fn command_music(&mut self, command: &WorldMusicCommand) -> bool {
    self
      .level
      .as_mut()
      .is_some_and(|level| level.music.command(&mut self.emitters, command, self.time.get_now()))
  }

  /// The level objects whose sounds play at the last frame, by the ids their helpers carry, ascending, each once.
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

  /// The level's own sounds read on a worker from `source`, none where they cannot be.
  fn read_sounds(source: &Arc<dyn WorldLevelSource>, workers: &LoadWorkers) -> LoaderOnce<WorldLevelSounds> {
    let reader: Arc<dyn WorldLevelSource> = Arc::clone(source);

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

  /// Takes the level's sounds once read; sounds read again on a reload start every schedule afresh at `now`.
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

  /// Starts every schedule afresh at `now`, as the first frame it plays does, letting go of whatever plays; a track
  /// played by hand plays again from its start.
  fn restart(&mut self, now: Duration) {
    let chosen: Option<String> = self
      .level
      .as_ref()
      .and_then(|level| level.music.get_chosen())
      .map(str::to_owned);

    self.level = self.read.as_ref().map(LevelSounds::new);
    self.channels = AmbientChannels::default();
    self.rain = RainSound::default();
    self.effects.clear();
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

  /// Moves the listener to the context's camera, with its velocity since the last frame: none on the first frame,
  /// where the camera jumped since, or where another viewport is heard, which no Doppler shift follows. Its up is made
  /// square to where it looks, so a pitched camera still hears left from right; looking along the context's up, it
  /// keeps its last up.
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

  /// Plays each strike's sound, delayed by its distance, dated as long before `now` as its stamp
  /// precedes the frame's.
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

  /// Starts the host one-shot sounds queued since the last frame at `now`; missing files play nothing.
  fn play_one_shots(&mut self, engine: XrayEngine, now: Duration) {
    for QueuedOneShotSound { one_shot, sound } in self.one_shots.try_iter() {
      self.emitters.play(
        engine,
        SoundPlay {
          is_2d: one_shot.is_2d,
          volume: one_shot.volume,
          ..SoundPlay::new(&sound, one_shot.kind, one_shot.position, now)
        },
      );
    }
  }

  /// `eff->sound.play_at_pos`: the effect's own sound, started over where it still plays.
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

  /// Sends the audio the scene's frame under `header` when one is due on the audio's clock, under the voice rules of
  /// `engine`: silent while held, every emitter's times on the audio's clock. Answers whether it went.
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

  /// The sounds the scene would play whose files are missing: its static sounds, its music, its zones', the channels of
  /// the ambient playing, and the rain.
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

      // Vanilla plays a track's two halves where its stereo file is missing, so then the halves may be missing.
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

    // A missing file is named once, however many sounds name it.
    findings.sort_by(|a, b| a.sound.cmp(&b.sound));
    findings.dedup_by(|a, b| a.sound == b.sound);
    findings
  }
}
