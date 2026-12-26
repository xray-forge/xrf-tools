use std::time::Duration;

use crate::acoustics::audio_spatialization::AudioSpatialization;
use crate::control::engine::audio_engine::AudioEngine;
use crate::scene::render::bank::sound_bank::SoundBank;
use crate::scene::render::stream_launcher::StreamLauncher;

/// Input of a control tick to each scene: the engine, the sound bank and streams, the spatialization, and the mixer's
/// clock.
pub(crate) struct SceneTick<'a> {
  pub(crate) engine: &'a mut AudioEngine,
  pub(crate) bank: &'a mut SoundBank,
  pub(crate) streams: &'a mut StreamLauncher,
  pub(crate) spatialization: AudioSpatialization,
  /// Mixer frame to advance the scene to.
  pub(crate) mixer_frame: u64,
  /// Rate of the mixer, in frames a second.
  pub(crate) rate: u32,
  /// Time ahead of the mixer's frame within which a starting sound gets its voice now, stamped with its start frame. It
  /// covers the next tick and the block its commands land in, so no start is late.
  pub(crate) lookahead: Duration,
}
