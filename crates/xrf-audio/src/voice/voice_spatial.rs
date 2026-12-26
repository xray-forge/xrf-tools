//! Acoustics effects of a voice: Steam Audio's when the build has them, otherwise a type without values, so the voice's
//! code is the same in both builds.

#[cfg(not(feature = "steam-audio"))]
pub(crate) use dry::VoiceSpatial;

#[cfg(feature = "steam-audio")]
pub(crate) use crate::acoustics::steam::voice_effects::VoiceEffects as VoiceSpatial;

#[cfg(not(feature = "steam-audio"))]
mod dry {
  use crate::acoustics::audio_acoustics::AudioAcoustics;
  use crate::acoustics::effects::spatial_block::SpatialBlock;
  use crate::voice::shared::voice_spatial_parameters::VoiceSpatialParameters;

  #[derive(Debug)]
  pub(crate) enum VoiceSpatial {}

  impl VoiceSpatial {
    pub(crate) fn for_acoustics(_: &AudioAcoustics, _: u32) -> Option<Box<Self>> {
      None
    }

    pub(crate) fn apply(&mut self, _: &VoiceSpatialParameters, _: &[f32]) -> SpatialBlock<'_> {
      match *self {}
    }
  }
}
