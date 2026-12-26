//! The mixer's reverb: Steam Audio's when the build has it, otherwise a type without values, so the mixer's code is the
//! same in both builds.

#[cfg(not(feature = "steam-audio"))]
pub(crate) use dry::MixerReverb;

#[cfg(feature = "steam-audio")]
pub(crate) use crate::acoustics::steam::mixer_reverb::MixerReverb;

#[cfg(not(feature = "steam-audio"))]
mod dry {
  use crate::acoustics::audio_acoustics::AudioAcoustics;
  use crate::acoustics::effects::stereo_buffers::StereoBuffers;

  pub(crate) enum MixerReverb {}

  impl MixerReverb {
    pub(crate) fn for_acoustics(_: &AudioAcoustics, _: u32) -> Option<Box<Self>> {
      None
    }

    pub(crate) fn apply(&mut self, _: [f32; 3], _: &[f32]) -> StereoBuffers<'_> {
      match *self {}
    }
  }
}
