#![expect(
  unsafe_code,
  reason = "calls Steam Audio's air absorption model, which audionimbus exposes as unsafe"
)]

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use audionimbus::{AirAbsorptionModel, AudioSettings, Context, ContextSettings, Hrtf, HrtfSettings};
use xrf_collections::HashMap;

use crate::acoustics::steam::mixer_reverb::MixerReverb;
use crate::acoustics::steam::steam_allocator::SteamAllocator;
use crate::acoustics::steam::steam_library::SteamLibrary;
use crate::acoustics::steam::steam_random::SteamRandom;
use crate::acoustics::steam::steam_space::SteamSpace;
use crate::acoustics::steam::voice_effects::VoiceEffects;
use crate::mixer::audio_mixer::AudioMixer;

/// Loaded Steam Audio: its context and one head-related transfer function per mixer rate.
///
/// Effects are made here off the audio thread and moved onto it with their voice.
pub(crate) struct SteamAudio {
  context: Context,
  /// Transfer functions by mixer rate.
  hrtfs: Mutex<HashMap<u32, Hrtf>>,
}

impl SteamAudio {
  /// Loads the library from `directory` and creates its context, or returns why it cannot.
  ///
  /// The context refuses a library of another version than this build binds before anything else is called.
  pub(crate) fn load(directory: &Path) -> Result<Self, String> {
    SteamLibrary::load(directory)?;

    let settings: ContextSettings = ContextSettings::new()
      .with_allocate_callback(SteamAllocator::allocate)
      .with_free_callback(SteamAllocator::free);
    let context: Context =
      Context::try_new(&settings).map_err(|error| format!("Steam Audio does not start: {error}"))?;
    let steam: Self = Self {
      context,
      hrtfs: Mutex::new(HashMap::new()),
    };

    steam.get_hrtf(AudioMixer::DEFAULT_OUTPUT_RATE)?;

    Ok(steam)
  }

  pub(crate) fn get_context(&self) -> &Context {
    &self.context
  }

  /// Returns the audio settings of every effect: one mixer block at a time, at `rate`.
  pub(crate) fn get_audio_settings(rate: u32) -> AudioSettings {
    AudioSettings {
      sampling_rate: rate,
      frame_size: AudioMixer::BLOCK_FRAMES as u32,
    }
  }

  /// Returns the default transfer function at `rate`, creating it on first use.
  pub(crate) fn get_hrtf(&self, rate: u32) -> Result<Hrtf, String> {
    let mut hrtfs = self.hrtfs.lock().unwrap_or_else(PoisonError::into_inner);

    if let Some(hrtf) = hrtfs.get(&rate) {
      return Ok(hrtf.clone());
    }

    let hrtf: Hrtf = Hrtf::try_new(&self.context, &Self::get_audio_settings(rate), &HrtfSettings::default())
      .map_err(|error| format!("Steam Audio's HRTF does not load at {rate} Hz: {error}"))?;

    hrtfs.insert(rate, hrtf.clone());

    Ok(hrtf)
  }

  /// Creates the effects of a spatial voice at `rate`.
  pub(crate) fn create_voice_effects(&self, rate: u32) -> Result<VoiceEffects, String> {
    VoiceEffects::new(&self.context, &Self::get_audio_settings(rate), self.get_hrtf(rate)?)
  }

  /// Creates the listener's reverb at `rate`; reverbs of one rate all render alike.
  pub(crate) fn create_reverb(&self, rate: u32) -> Result<MixerReverb, String> {
    SteamRandom::restart_for(|| MixerReverb::new(&self.context, &Self::get_audio_settings(rate)))
  }

  /// Returns the share of each band the air lets through between `source` and `listener`, both in the game's space, by
  /// Steam Audio's default model.
  pub(crate) fn get_air_absorption(&self, source: [f32; 3], listener: [f32; 3]) -> [f32; 3] {
    let (source, listener) = (SteamSpace::convert_point(source), SteamSpace::convert_point(listener));

    // SAFETY: the default model takes no callback, which is what the call cannot take safely.
    unsafe { audionimbus::model::air_absorption(&self.context, source, listener, &AirAbsorptionModel::Default) }.0
  }
}
