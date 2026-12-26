use std::time::Duration;

use xrf_audio_scene::{AudioListener, AudioSceneEmitter};

use crate::acoustics::scene::scene_acoustics::SceneAcoustics;
use crate::acoustics::scene::source_acoustics::SourceAcoustics;
use crate::scene::render::bank::banked_sound::BankedSound;
use crate::scene::render::bank::sound_bank::SoundBank;
use crate::scene::render::emitter_culling::EmitterCulling;
use crate::scene::render::emitter_loudness::EmitterLoudness;
use crate::scene::render::scene::emitter::emitter_position::EmitterPosition;
use crate::scene::render::scene::emitter::real_voice::RealVoice;
use crate::scene::render::scene::scene_assets::SceneAssets;
use crate::scene::render::scene::tick_time::TickTime;
use crate::scene::report::audio_scene_finding::AudioSceneFinding;
use crate::voice::shared::voice_parameters::VoiceParameters;
use crate::voice::shared::voice_spatial_parameters::VoiceSpatialParameters;

/// Playback state of an emitter: its sound, loudness and acoustics, and the voice it holds.
pub(crate) struct RenderedEmitter {
  pub(crate) emitter: AudioSceneEmitter,
  pub(crate) sound: BankedSound,
  pub(crate) loudness: Option<EmitterLoudness>,
  pub(crate) culling: EmitterCulling,
  pub(crate) distance: Option<f32>,
  pub(crate) voice: Option<RealVoice>,
  /// Whether it ranked among the loudest at the last tick.
  pub(crate) is_ranked: bool,
  /// Effect of the walls on its sound as of the last tick.
  pub(crate) acoustics: SourceAcoustics,
  /// Acoustics parameters as of the last tick, for the report; `None` when it plays dry.
  pub(crate) spatial: Option<VoiceSpatialParameters>,
  /// Times its voice was restarted at its due position after starving or ending early.
  pub(crate) restarts: u32,
  /// Whether nothing more plays: the sound ended, faded out after a stop, or was refused.
  pub(crate) is_done: bool,
  /// Generation of the last frame that named it; it ends once a newer frame does not.
  pub(crate) seen: u64,
}

impl RenderedEmitter {
  /// Creates the state of `emitter`, first named by the frame `generation`, before its sound is requested.
  pub(crate) fn new(emitter: AudioSceneEmitter, generation: u64) -> Self {
    Self {
      emitter,
      sound: BankedSound::Loading,
      loudness: None,
      culling: EmitterCulling {
        is_audible: false,
        priority: 0.0,
      },
      distance: None,
      voice: None,
      is_ranked: false,
      acoustics: SourceAcoustics::default(),
      spatial: None,
      restarts: 0,
      is_done: false,
      seen: generation,
    }
  }

  /// Returns whether the acoustics place its sound: they run, and the sound is mono and not 2D. A stereo file plays as
  /// recorded, as in both engines.
  pub(crate) fn is_placeable(&self, acoustics: &SceneAcoustics) -> bool {
    acoustics.is_running() && !self.emitter.is_2d && self.sound.get_channel_count() == Some(1)
  }

  /// Advances the emitter to the tick's time, requesting its sound from `bank` and recording an unplayable one in
  /// `findings`.
  ///
  /// Returns whether the emitter is a candidate for a target. One that starts within the horizon is, so its voice waits
  /// in the mixer.
  pub(crate) fn simulate(
    &mut self,
    listener: &AudioListener,
    TickTime { now, horizon, seconds }: TickTime,
    bank: &mut SoundBank,
    assets: &SceneAssets,
    findings: &mut Vec<AudioSceneFinding>,
  ) -> bool {
    if self.is_done || horizon < self.emitter.start {
      return false;
    }

    if matches!(self.sound, BankedSound::Loading) {
      self.sound = bank.get(&assets.scope, &assets.source, &self.emitter.sound);
    }

    if let BankedSound::Refused(reason) = &self.sound {
      AudioSceneFinding::record(findings, &self.emitter.sound, reason.clone());
      self.is_done = true;

      return false;
    }

    if self.locate(now).is_none() && !matches!(self.sound, BankedSound::Loading) {
      self.is_done = true;

      return false;
    }

    let emitter: &AudioSceneEmitter = &self.emitter;
    let is_stopping: bool = emitter.stop.is_some_and(|stop| now >= stop);
    let distance: Option<f32> = (!emitter.is_2d).then(|| {
      let [x, y, z] = std::array::from_fn::<f32, 3, _>(|axis| emitter.position[axis] - listener.position[axis]);

      (x * x + y * y + z * z).sqrt()
    });
    let loudness: &mut EmitterLoudness = self.loudness.get_or_insert_with(EmitterLoudness::start);

    self.culling = loudness.update(emitter, distance, seconds, is_stopping);
    self.distance = distance;

    if is_stopping && loudness.is_faded() {
      self.is_done = true;

      return false;
    }

    self.culling.is_audible && !matches!(self.sound, BankedSound::Loading)
  }

  /// Returns the position in its sound at `now`, from its start, offset, speed and loop, or `None` while the sound
  /// loads and once an unlooped one is over.
  pub(crate) fn locate(&self, now: Duration) -> Option<EmitterPosition> {
    let (frames, sample_rate): (u64, u32) = match &self.sound {
      BankedSound::Decoded(sound) => (sound.get_frames_count() as u64, sound.get_sample_rate()),
      BankedSound::Streamed { format, .. } => (format.frames_count, format.sample_rate),
      BankedSound::Loading | BankedSound::Refused(_) => return None,
    };
    let emitter: &AudioSceneEmitter = &self.emitter;
    let played: f64 = now.saturating_sub(emitter.start).as_secs_f64()
      * f64::from(VoiceParameters::sanitize_rate(emitter.frequency))
      + emitter.offset.as_secs_f64();
    let frame: u64 = (played * f64::from(sample_rate)) as u64;

    if frames == 0 {
      return None;
    }

    if emitter.is_looped {
      Some(EmitterPosition {
        frame: frame % frames,
        frames,
        sample_rate,
      })
    } else {
      (frame < frames).then_some(EmitterPosition {
        frame,
        frames,
        sample_rate,
      })
    }
  }
}
