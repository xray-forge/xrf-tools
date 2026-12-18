use audionimbus::{
  AudioBufferMut, AudioBufferRef, AudioSettings, BinauralEffect, BinauralEffectParams, BinauralEffectSettings, Context,
  DirectEffect, DirectEffectParams, DirectEffectSettings, Direction, Equalizer, Hrtf, HrtfInterpolation, PanningEffect,
  PanningEffectParams, PanningEffectSettings, SpeakerLayout, Transmission,
};

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::acoustics::audio_spatialization::AudioSpatialization;
use crate::acoustics::effects::spatial_block::SpatialBlock;
use crate::acoustics::effects::stereo_buffers::StereoBuffers;
use crate::mixer::audio_mixer::AudioMixer;
use crate::voice::shared::voice_spatial_parameters::VoiceSpatialParameters;

/// A spatial voice's Steam Audio effects, made on the control side and run on the audio thread a block at a time: the
/// direct path (distance, air, occlusion and what the walls let through), then both ears, through the HRTF or panned.
pub(crate) struct VoiceEffects {
  direct: DirectEffect,
  binaural: BinauralEffect,
  /// Kept whole, so a block only moves its direction rather than taking another hold on the HRTF.
  binaural_params: BinauralEffectParams,
  panning: PanningEffect,
  /// The block after the direct path.
  direct_out: Box<[f32]>,
  /// Both ears, the left's frames then the right's.
  stereo: Box<[f32]>,
  /// Both ears through the way the last block took, faded out over a block that switches between the HRTF and panning.
  fading: Box<[f32]>,
  /// How the last block reached the ears, none before the first.
  last_ears: Option<AudioSpatialization>,
  /// Mixer rate the effects are tuned to.
  rate: u32,
}

impl std::fmt::Debug for VoiceEffects {
  fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
    formatter
      .debug_struct("VoiceEffects")
      .field("rate", &self.rate)
      .finish_non_exhaustive()
  }
}

impl VoiceEffects {
  /// Creates the effects `acoustics` give a spatial voice at `rate`; `None` when they cannot be made and the voice
  /// plays dry.
  pub(crate) fn for_acoustics(acoustics: &AudioAcoustics, rate: u32) -> Option<Box<Self>> {
    acoustics
      .get_steam()?
      .create_voice_effects(rate)
      .inspect_err(|error| log::warn!("A sound plays dry: {error}"))
      .ok()
      .map(Box::new)
  }

  pub(crate) fn new(context: &Context, settings: &AudioSettings, hrtf: Hrtf) -> Result<Self, String> {
    let failed = |what: &str, error: audionimbus::SteamAudioError| format!("Steam Audio's {what} is not made: {error}");

    Ok(Self {
      rate: settings.sampling_rate,
      direct: DirectEffect::try_new(context, settings, &DirectEffectSettings { num_channels: 1 })
        .map_err(|error| failed("direct effect", error))?,
      binaural: BinauralEffect::try_new(context, settings, &BinauralEffectSettings { hrtf: hrtf.clone() })
        .map_err(|error| failed("binaural effect", error))?,
      binaural_params: BinauralEffectParams {
        direction: Direction::new(0.0, 0.0, -1.0),
        // todo: On ARM (Apple Silicon) Steam Audio's bilinear HRTF loses the interaural time difference: its NEON
        // `float4::round` adds half without rounding, so the phase wrap after interpolation leaves every bin at ±π,
        // the filter at -|H|. x86 is right. Up to 4.8.1 no release fixes it; check again when upgrading Steam Audio.
        interpolation: HrtfInterpolation::Bilinear,
        spatial_blend: 1.0,
        hrtf,
        peak_delays: None,
      },
      panning: PanningEffect::try_new(
        context,
        settings,
        &PanningEffectSettings {
          speaker_layout: SpeakerLayout::Stereo,
        },
      )
      .map_err(|error| failed("panning effect", error))?,
      direct_out: vec![0.0; AudioMixer::BLOCK_FRAMES].into_boxed_slice(),
      stereo: vec![0.0; AudioMixer::BLOCK_FRAMES * 2].into_boxed_slice(),
      fading: vec![0.0; AudioMixer::BLOCK_FRAMES * 2].into_boxed_slice(),
      last_ears: None,
    })
  }

  #[cfg(test)]
  pub(crate) fn get_rate(&self) -> u32 {
    self.rate
  }

  /// Renders one mono block of [`AudioMixer::BLOCK_FRAMES`] frames through the direct path and onto both ears.
  ///
  /// A block that switches between the HRTF and panning crossfades over its frames, the new effect started afresh, so
  /// the switch neither clicks nor replays an old tail.
  pub(crate) fn apply(&mut self, parameters: &VoiceSpatialParameters, mono: &[f32]) -> SpatialBlock<'_> {
    let direct: DirectEffectParams = DirectEffectParams {
      distance_attenuation: Some(parameters.attenuation),
      air_absorption: Some(Equalizer(parameters.air_absorption)),
      directivity: None,
      occlusion: Some(parameters.occlusion),
      transmission: Some(Transmission::FrequencyDependent(Equalizer(parameters.transmission))),
    };
    let [x, y, z] = parameters.direction;

    // Buffers of the block's length and the effects' channel counts are always accepted, so the answers carry nothing.
    if let (Ok(input), Ok(mut output)) = (
      AudioBufferRef::try_from(mono),
      AudioBufferMut::try_from(&mut self.direct_out[..]),
    ) {
      let _ = self.direct.apply(&direct, &input, &mut output);
    }

    let ears: AudioSpatialization = if parameters.is_binaural {
      AudioSpatialization::Headphones
    } else {
      AudioSpatialization::Speakers
    };
    let switched: Option<AudioSpatialization> = self.last_ears.replace(ears).filter(|last| *last != ears);

    if let Some(last) = switched {
      self.render_ears(last, [x, y, z]);
      self.fading.copy_from_slice(&self.stereo);

      match ears {
        AudioSpatialization::Headphones => self.binaural.reset(),
        AudioSpatialization::Speakers => self.panning.reset(),
      }
    }

    self.render_ears(ears, [x, y, z]);

    if switched.is_some() {
      self.cross_from_fading();
    }

    let (left, right) = self.stereo.split_at(AudioMixer::BLOCK_FRAMES);

    SpatialBlock {
      direct: &self.direct_out,
      stereo: StereoBuffers { left, right },
    }
  }

  /// Puts the direct path's block onto both ears as `ears` says, from `direction` in the listener's space.
  fn render_ears(&mut self, ears: AudioSpatialization, [x, y, z]: [f32; 3]) {
    // Buffers of the block's length and the effects' channel counts are always accepted, so the answers carry nothing.
    if let (Ok(input), Ok(mut output)) = (
      AudioBufferRef::try_from(&self.direct_out[..]),
      AudioBufferMut::try_new(&mut self.stereo[..], 2),
    ) {
      match ears {
        AudioSpatialization::Headphones => {
          self.binaural_params.direction = Direction::new(x, y, z);
          let _ = self.binaural.apply(&self.binaural_params, &input, &mut output);
        }
        AudioSpatialization::Speakers => {
          let panning: PanningEffectParams = PanningEffectParams {
            direction: Direction::new(x, y, z),
          };

          let _ = self.panning.apply(&panning, &input, &mut output);
        }
      }
    }
  }

  /// Crosses each ear from the faded way's block to the new one's over the block's frames.
  fn cross_from_fading(&mut self) {
    let frames: usize = AudioMixer::BLOCK_FRAMES;

    for (ear, faded) in self
      .stereo
      .chunks_exact_mut(frames)
      .zip(self.fading.chunks_exact(frames))
    {
      for (frame, (sample, old)) in ear.iter_mut().zip(faded).enumerate() {
        let share: f32 = (frame + 1) as f32 / frames as f32;

        *sample = old + (*sample - old) * share;
      }
    }
  }
}
