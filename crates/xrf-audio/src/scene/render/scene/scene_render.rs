use std::sync::Arc;
use std::time::Duration;

use xrf_audio_scene::{AudioBus, AudioEngineProfile, AudioListener, AudioSceneEmitter, AudioSceneFrame};
use xrf_collections::HashMap;

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::acoustics::audio_spatialization::AudioSpatialization;
use crate::acoustics::listener_space::ListenerSpace;
use crate::acoustics::scene::scene_acoustics::SceneAcoustics;
use crate::acoustics::scene::simulated_source::SimulatedSource;
use crate::acoustics::scene::simulation_pace::SimulationPace;
use crate::acoustics::scene::source_acoustics::SourceAcoustics;
use crate::control::audio_play::AudioPlay;
use crate::control::engine::audio_engine::AudioEngine;
use crate::control::server::audio_gains::AudioGains;
use crate::decode::stream::sound_stream_start::SoundStreamStart;
use crate::decode::stream::stream_control::StreamControl;
use crate::scene::host::audio_scene_geometry::AudioSceneGeometry;
use crate::scene::render::bank::banked_sound::BankedSound;
use crate::scene::render::bank::sound_bank::SoundBank;
use crate::scene::render::emitter_loudness::EmitterLoudness;
use crate::scene::render::listener_pan::ListenerPan;
use crate::scene::render::scene::emitter::emitter_position::EmitterPosition;
use crate::scene::render::scene::emitter::real_voice::RealVoice;
use crate::scene::render::scene::emitter::rendered_emitter::RenderedEmitter;
use crate::scene::render::scene::scene_assets::SceneAssets;
use crate::scene::render::scene::scene_clock::SceneClock;
use crate::scene::render::scene::scene_tick::SceneTick;
use crate::scene::render::scene::tick_time::TickTime;
use crate::scene::report::audio_emitter_report::AudioEmitterReport;
use crate::scene::report::audio_scene_finding::AudioSceneFinding;
use crate::scene::report::audio_scene_report::AudioSceneReport;
use crate::voice::playback::audio_voice_playback::AudioVoicePlayback;
use crate::voice::playback::audio_voice_state::AudioVoiceState;
use crate::voice::shared::voice_parameters::VoiceParameters;
use crate::voice::shared::voice_spatial_parameters::VoiceSpatialParameters;
use crate::voice::voice_source::VoiceSource;
use crate::voice::voice_spatial::VoiceSpatial;

/// One scene as the control thread plays it: every emitter its frames name simulates on the scene's clock, and the
/// loudest, up to the engine's targets, hold a voice placed where that clock says.
///
/// Where the acoustics run, a spatial mono sound is heard through them: distance, air, the walls in its way, both ears
/// and its reverb share. Elsewhere it plays dry, by the distance curve and panning. Its pitch follows its own motion
/// and the listener's.
pub(crate) struct SceneRender {
  scene: u32,
  profile: AudioEngineProfile,
  clock: SceneClock,
  listener: AudioListener,
  is_audible: bool,
  /// Whether the host named its room the one the mixer's reverb follows.
  is_room_heard: bool,
  heard: [bool; AudioBus::COUNT],
  /// How much of it is heard, moving toward heard or silent over [`Self::FADE`].
  presence: f32,
  emitters: HashMap<u64, RenderedEmitter>,
  acoustics: SceneAcoustics,
  /// The scene's time at the last tick.
  ticked_at: Option<Duration>,
  findings: Vec<AudioSceneFinding>,
  /// Candidates for a target at the last tick, loudest first.
  ranked: Vec<RankedEmitter>,
  /// The spatial sounds handed to the simulation at the last tick.
  simulated: Vec<SimulatedSource>,
  real_voices: u32,
}

/// A candidate for a target, and how much it deserves one.
struct RankedEmitter {
  priority: f32,
  id: u64,
}

impl RankedEmitter {
  /// The more deserving first, equals by their ids: the emitters are kept in no order, and the ranking decides which
  /// voices start in which order, so a scene played twice from the same frames comes out the same.
  fn compare(a: &Self, b: &Self) -> std::cmp::Ordering {
    b.priority.total_cmp(&a.priority).then(a.id.cmp(&b.id))
  }
}

impl SceneRender {
  /// How long a scene takes to fall silent or be heard again as the listener moves between scenes.
  const FADE: Duration = Duration::from_millis(250);

  /// The spatial voices heard through the HRTF on headphones, the loudest first; the rest are panned, which costs a
  /// fifth as much.
  const BINAURAL_VOICES: usize = 64;

  /// Ranks past the last of [`Self::BINAURAL_VOICES`] a voice heard through the HRTF may fall and keep it.
  const BINAURAL_GRACE: usize = 8;

  /// How much of a spatial sound the listener's reverb hears.
  const REVERB_SEND: f32 = 0.5;

  /// A scene heard through `acoustics`, its walls where `geometry` has them, simulated at `pace`.
  pub(crate) fn new(
    acoustics: &AudioAcoustics,
    geometry: Option<Arc<dyn AudioSceneGeometry>>,
    pace: SimulationPace,
  ) -> Self {
    Self {
      scene: 0,
      profile: AudioEngineProfile::default(),
      clock: SceneClock::default(),
      listener: AudioListener::default(),
      is_audible: false,
      is_room_heard: false,
      heard: [true; AudioBus::COUNT],
      presence: 0.0,
      emitters: HashMap::new(),
      acoustics: SceneAcoustics::open(acoustics, geometry, pace),
      ticked_at: None,
      findings: Vec::new(),
      ranked: Vec::new(),
      simulated: Vec::new(),
      real_voices: 0,
    }
  }

  pub(crate) fn get_scene(&self) -> u32 {
    self.scene
  }

  /// Takes the scene's latest frame, arriving at mixer frame `mixer_frame` of `rate`: its emitters replace the ones
  /// before, a play no longer named ending.
  pub(crate) fn take(&mut self, frame: &AudioSceneFrame, mixer_frame: u64, rate: u32, generation: u64) {
    self.scene = frame.scene;
    self.profile = frame.profile;
    self.listener = frame.listener;
    self.is_audible = frame.is_audible;
    self.is_room_heard = frame.is_room_heard;
    self.heard = frame.heard;

    if self.clock.follow(frame.time, mixer_frame, rate) {
      log::debug!("Scene {}'s clock anchored again at {:?}", frame.scene, frame.time);
    }

    for emitter in &frame.emitters {
      self
        .emitters
        .entry(emitter.id)
        .and_modify(|rendered| {
          rendered.emitter.clone_from(emitter);
          rendered.seen = generation;
        })
        .or_insert_with(|| RenderedEmitter::new(emitter.clone(), generation));
    }
  }

  /// Plays the scene on to the tick's mixer frame, its sounds read through `assets`, ending the plays the last frame
  /// did not name and handing the acoustics where the spatial ones are.
  pub(crate) fn tick(&mut self, mut tick: SceneTick<'_>, assets: &SceneAssets, generation: u64) {
    self.let_go_unnamed(tick.engine, generation);

    let Some(now) = self.clock.get_time(tick.mixer_frame, tick.rate) else {
      return;
    };
    let seconds: f32 = self.ticked_at.map_or(0.0, |at| now.saturating_sub(at).as_secs_f32());
    let moment: TickTime = TickTime {
      now,
      horizon: now + tick.lookahead,
      seconds,
    };

    self.ticked_at = Some(now);
    self.presence = self.approach_presence(seconds);
    self.rank(moment, tick.bank, assets);

    if self.acoustics.is_running() {
      self.acoustics.simulate(&self.listener, &self.simulated, now);
    }

    self.realize_ranked(&mut tick, now, seconds);
    self.let_go_unranked(tick.engine);
  }

  /// Ends the plays the frame of `generation` no longer names, letting go of their voices.
  fn let_go_unnamed(&mut self, engine: &mut AudioEngine, generation: u64) {
    self.emitters.retain(|_, rendered| {
      let is_named: bool = rendered.seen == generation;

      if !is_named && let Some(voice) = rendered.voice.take() {
        engine.let_go(voice.id);
      }

      is_named
    });
  }

  /// Simulates every emitter on to `moment` and ranks the candidates, the loudest up to the engine's targets, marking
  /// each ranked one and listing the spatial ones for the acoustics.
  fn rank(&mut self, moment: TickTime, bank: &mut SoundBank, assets: &SceneAssets) {
    self.ranked.clear();

    for (id, rendered) in &mut self.emitters {
      if rendered.simulate(&self.listener, moment, bank, assets, &mut self.findings) {
        self.ranked.push(RankedEmitter {
          priority: rendered.culling.priority,
          id: *id,
        });
      }
    }

    let targets: usize = self.profile.get_targets();

    // A scene faded out holds no voice: its emitters simulate on, and take voices again where their clocks say once it
    // is heard, so silent scenes never crowd the pool.
    if self.presence <= 0.0 {
      self.ranked.clear();
    }

    if self.ranked.len() > targets {
      self.ranked.select_nth_unstable_by(targets, RankedEmitter::compare);
      self.ranked.truncate(targets);
    }

    self.ranked.sort_unstable_by(RankedEmitter::compare);

    for rendered in self.emitters.values_mut() {
      rendered.is_ranked = false;
    }

    self.simulated.clear();

    for ranked in &self.ranked {
      if let Some(rendered) = self.emitters.get_mut(&ranked.id) {
        rendered.is_ranked = true;

        if rendered.is_placeable(&self.acoustics) {
          self.simulated.push(SimulatedSource {
            id: ranked.id,
            position: rendered.emitter.position,
          });
        }
      }
    }
  }

  /// Gives each ranked emitter its voice, loudest first, the places heard through the HRTF going to those that hold
  /// one and then to the loudest of the rest.
  fn realize_ranked(&mut self, tick: &mut SceneTick<'_>, now: Duration, seconds: f32) {
    // Taken out for the while, so each emitter is realized against the scene it belongs to.
    let mut emitters: HashMap<u64, RenderedEmitter> = std::mem::take(&mut self.emitters);
    let ranked: Vec<RankedEmitter> = std::mem::take(&mut self.ranked);
    let binaural: usize = match tick.spatialization {
      AudioSpatialization::Headphones => Self::BINAURAL_VOICES,
      AudioSpatialization::Speakers => 0,
    };
    // A voice heard through the HRTF keeps its place while it ranks within a few of the last, so voices whose loudness
    // hovers about the last place do not trade it every tick; the places it leaves go to the loudest of the rest.
    let is_holding = |index: usize, rendered: &RenderedEmitter| {
      index < binaural + Self::BINAURAL_GRACE
        && rendered.voice.is_some()
        && rendered.spatial.is_some_and(|spatial| spatial.is_binaural)
    };
    let mut held: usize = ranked
      .iter()
      .enumerate()
      .filter(|(index, ranked)| {
        emitters
          .get(&ranked.id)
          .is_some_and(|rendered| !rendered.is_done && is_holding(*index, rendered))
      })
      .count()
      .min(binaural);
    let mut open: usize = binaural - held;

    self.real_voices = 0;

    for (index, ranked) in ranked.iter().enumerate() {
      let Some(rendered) = emitters.get_mut(&ranked.id) else {
        continue;
      };

      if rendered.is_done {
        continue;
      }

      let is_placeable: bool = rendered.is_placeable(&self.acoustics);
      let is_held: bool = is_placeable && held > 0 && is_holding(index, rendered);
      let is_opened: bool = !is_held && is_placeable && open > 0;
      let ears: AudioSpatialization = if is_held || is_opened {
        AudioSpatialization::Headphones
      } else {
        AudioSpatialization::Speakers
      };

      held -= usize::from(is_held);

      if self.realize(rendered, tick, now, seconds, ears) {
        self.real_voices += 1;
        open -= usize::from(is_opened);
      }
    }

    self.emitters = emitters;
    self.ranked = ranked;
  }

  /// Lets go of the voices of emitters that fell out of the ranking or are done, and of how the acoustics heard them.
  fn let_go_unranked(&mut self, engine: &mut AudioEngine) {
    for rendered in self.emitters.values_mut() {
      if !rendered.is_ranked || rendered.is_done {
        rendered.spatial = None;

        if let Some(voice) = rendered.voice.take() {
          engine.let_go(voice.id);
        }
      }
    }
  }

  /// The decay times of its room, each band's in seconds, where the host named its room the one heard and its acoustics
  /// run; none otherwise. The mixer has one reverb, which follows that room alone.
  pub(crate) fn get_listener_reverb_times(&self) -> Option<[f32; 3]> {
    (self.is_room_heard && self.acoustics.is_running()).then(|| self.acoustics.get_reverb_times())
  }

  /// Ends every voice, as a scene closing does.
  pub(crate) fn close(&mut self, engine: &mut AudioEngine) {
    for rendered in self.emitters.values_mut() {
      if let Some(voice) = rendered.voice.take() {
        engine.let_go(voice.id);
      }
    }

    self.emitters.clear();
  }

  pub(crate) fn report(&self) -> AudioSceneReport {
    AudioSceneReport {
      emitters: self
        .emitters
        .values()
        .map(|rendered| {
          let spatial: VoiceSpatialParameters = rendered.spatial.unwrap_or(VoiceSpatialParameters {
            reverb_send: 0.0,
            is_binaural: false,
            ..VoiceSpatialParameters::default()
          });

          AudioEmitterReport {
            id: rendered.emitter.id,
            // One culled, past its range or below the cull, is silent whatever its voice would be handed.
            gain: rendered
              .loudness
              .filter(|_| rendered.culling.is_audible)
              .map_or(0.0, |loudness| {
                loudness.get_gain(&rendered.emitter)
                  * EmitterLoudness::get_attenuation(&rendered.emitter, rendered.distance)
              }),
            occlusion: spatial.occlusion,
            transmission: spatial.transmission,
            reverb_send: spatial.reverb_send,
            is_binaural: spatial.is_binaural && rendered.voice.is_some(),
            is_real: rendered.voice.is_some(),
            is_loading: matches!(rendered.sound, BankedSound::Loading),
            restarts: rendered.restarts,
          }
        })
        .collect(),
      findings: self.findings.clone(),
      real_voices: self.real_voices,
      targets: self.profile.get_targets() as u32,
      mixer_load: 0.0,
      gains: AudioGains::default(),
      acoustics: self.acoustics.report(),
    }
  }

  /// Gives an emitter a voice where its clock puts its sound at `now`, starting one where it has none or its voice
  /// ended or starved, and sets how it is heard: through the HRTF or panned as `ears` says, the walls eased over
  /// `seconds`. Answers whether it holds a voice.
  fn realize(
    &mut self,
    rendered: &mut RenderedEmitter,
    tick: &mut SceneTick<'_>,
    now: Duration,
    seconds: f32,
    ears: AudioSpatialization,
  ) -> bool {
    let Some(place) = rendered.locate(now) else {
      return false;
    };
    let frequency: f32 = VoiceParameters::sanitize_rate(rendered.emitter.frequency);
    let starved: Option<RealVoice> = rendered
      .voice
      .take_if(|voice| Self::is_starved(tick.engine.get_playback(voice.id), voice, &place, tick));
    let engine: &mut AudioEngine = &mut *tick.engine;

    if let Some(voice) = starved {
      engine.let_go(voice.id);

      if let Some(failure) = voice.stream.as_ref().and_then(StreamControl::get_failure) {
        self.refuse(rendered, failure);

        return false;
      }

      rendered.restarts += 1;
    }

    // A voice keeps how it started: one whose effects could not be made plays dry to its end.
    let mut is_spatial: bool = match &rendered.voice {
      Some(voice) => voice.is_spatial,
      None => rendered.is_placeable(&self.acoustics),
    };
    let spatial: Option<Box<VoiceSpatial>> = if is_spatial && rendered.voice.is_none() {
      self.acoustics.create_voice_spatial(tick.rate)
    } else {
      None
    };

    is_spatial &= rendered.voice.is_some() || spatial.is_some();

    let emitter: &AudioSceneEmitter = &rendered.emitter;
    let scale: f32 = rendered.loudness.map_or(0.0, |loudness| loudness.get_gain(emitter))
      * self.presence
      * f32::from(u8::from(self.heard[emitter.bus.get_index()]));
    let attenuation: f32 = EmitterLoudness::get_attenuation(emitter, rendered.distance);
    let rate: f32 = if emitter.is_2d {
      frequency
    } else {
      frequency * ListenerSpace::get_doppler(&self.listener, emitter.position, rendered.velocity)
    };

    // A voice starting takes the walls as they stand; one playing eases toward each new simulation.
    rendered.acoustics = match (is_spatial, rendered.voice.is_some()) {
      (true, true) => {
        let mut acoustics: SourceAcoustics = rendered.acoustics;

        acoustics.approach(self.acoustics.get_source(emitter.id), seconds);
        acoustics
      }
      (true, false) => self.acoustics.get_source(emitter.id),
      (false, _) => SourceAcoustics::default(),
    };
    rendered.spatial = is_spatial.then(|| VoiceSpatialParameters {
      direction: ListenerSpace::get_direction(&self.listener, emitter.position),
      attenuation,
      air_absorption: self.acoustics.get_air_absorption(&self.listener, emitter.position),
      occlusion: rendered.acoustics.occlusion,
      transmission: rendered.acoustics.transmission,
      reverb_send: if emitter.has_reverb { Self::REVERB_SEND } else { 0.0 },
      is_binaural: ears == AudioSpatialization::Headphones,
    });

    // A spatial voice takes its distance through the acoustics; a dry one in its gain, panned.
    let gain: f32 = if is_spatial { scale } else { scale * attenuation };
    let pan: [f32; 2] = if is_spatial || rendered.sound.get_channel_count() == Some(2) {
      [1.0, 1.0]
    } else {
      ListenerPan::of(&self.listener, emitter.position, emitter.is_2d)
    };

    if let Some(voice) = &mut rendered.voice {
      engine.set_voice_gain(voice.id, gain);
      engine.set_voice_pan(voice.id, pan);
      engine.set_voice_rate(voice.id, rate);
      voice.reckon(tick.mixer_frame, place.sample_rate, tick.rate, rate);

      if let Some(spatial) = &rendered.spatial {
        engine.set_voice_spatial(voice.id, spatial);
      }

      return true;
    }

    let start: SoundStreamStart = SoundStreamStart {
      frame: place.frame,
      is_looped: emitter.is_looped,
    };
    let bus: AudioBus = emitter.bus;
    let source: Result<VoiceSource, String> = match &rendered.sound {
      BankedSound::Decoded(sound) => Ok(VoiceSource::Decoded {
        sound: Arc::clone(sound),
        start_frame: start.frame,
        is_looped: start.is_looped,
      }),
      BankedSound::Streamed { bytes, format } => tick
        .streams
        .start(Arc::clone(bytes), *format, start)
        .map(VoiceSource::Streamed)
        .map_err(|error| error.to_string()),
      BankedSound::Loading | BankedSound::Refused(_) => return false,
    };
    let source: VoiceSource = match source {
      Ok(source) => source,
      Err(reason) => {
        self.refuse(rendered, reason);

        return false;
      }
    };
    let stream: Option<StreamControl> = source.get_stream_control();
    // Its first frame plays at the mixer frame its clock puts it at: where it stands now, or where it starts ahead.
    let at: u64 = self
      .clock
      .get_frame(now.max(rendered.emitter.start), tick.rate)
      .unwrap_or(tick.mixer_frame);
    let play: AudioPlay = AudioPlay {
      gain,
      rate,
      pan,
      at: Some(at),
      ..AudioPlay::new(source, bus)
    };
    let started = match (spatial, &rendered.spatial) {
      (Some(spatial), Some(parameters)) => tick.engine.play_spatial(play, spatial, parameters),
      _ => tick.engine.play(play),
    };

    match started {
      Ok(id) => {
        rendered.voice = Some(RealVoice {
          id,
          stream,
          due: place.frame as f64,
          reckoned_at: at,
          rate,
          is_spatial,
        });

        true
      }
      Err(error) => {
        AudioSceneFinding::record(
          &mut self.findings,
          &rendered.emitter.sound,
          format!("No voice was left for it: {error}"),
        );

        false
      }
    }
  }

  /// Whether a voice ended while its emitter plays on, or lags its own reckoning by more than [`SceneClock::DRIFT`],
  /// as a stream its decoder has not fed does.
  ///
  /// The lag is measured from the voice's own start at the rates it was set to, never the scene's clock, so neither a
  /// re-anchored clock nor a Doppler shift moves a voice. A voice the mixer has not taken up is never starved.
  fn is_starved(
    playback: AudioVoicePlayback,
    voice: &RealVoice,
    place: &EmitterPosition,
    tick: &SceneTick<'_>,
  ) -> bool {
    match playback.state {
      AudioVoiceState::Ended => true,
      AudioVoiceState::Starting => false,
      AudioVoiceState::Playing | AudioVoiceState::Paused => {
        let frames: i64 = place.frames.max(1).cast_signed();
        let due: i64 = voice.get_due(tick.mixer_frame, place.sample_rate, tick.rate) as i64;
        let behind: i64 = (due - playback.frame.cast_signed()).rem_euclid(frames);
        let allowed: f64 = SceneClock::DRIFT.as_secs_f64() * f64::from(place.sample_rate) * f64::from(voice.rate);

        // A lag past half the sound is the voice ahead across the loop seam, not behind.
        behind < frames / 2 && behind as f64 > allowed
      }
    }
  }

  /// Ends an emitter for good, its sound refused for `reason`.
  fn refuse(&mut self, rendered: &mut RenderedEmitter, reason: String) {
    rendered.is_done = true;
    rendered.voice = None;
    AudioSceneFinding::record(&mut self.findings, &rendered.emitter.sound, reason);
  }

  /// How much of the scene is heard `seconds` on, moving toward heard or silent.
  fn approach_presence(&self, seconds: f32) -> f32 {
    let step: f32 = seconds / Self::FADE.as_secs_f32();

    if self.is_audible {
      (self.presence + step).min(1.0)
    } else {
      (self.presence - step).max(0.0)
    }
  }
}
