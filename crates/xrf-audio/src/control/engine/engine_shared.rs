use std::sync::Arc;

use crate::acoustics::audio_acoustics::AudioAcoustics;
use crate::mixer::meter::audio_mixer_meter::AudioMixerMeter;
use crate::mixer::reverb::reverb_parameters::ReverbParameters;
use crate::voice::shared::voice_parameters::VoiceParameters;
use crate::voice::shared::voice_status::VoiceStatus;

/// State shared by an engine and its mixer: each slot's controls, written by the control side, each slot's status,
/// written by the audio thread, the mixer's meter, the acoustics, and the reverb's decay times.
#[derive(Clone)]
pub(crate) struct EngineShared {
  pub(crate) parameters: Arc<[VoiceParameters]>,
  pub(crate) statuses: Arc<[VoiceStatus]>,
  pub(crate) meter: AudioMixerMeter,
  pub(crate) acoustics: AudioAcoustics,
  pub(crate) reverb: Arc<ReverbParameters>,
}
