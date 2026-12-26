use xrf_audio_scene::AudioBus;

use crate::mixer::tap::mixer_tap::MixerTap;
use crate::voice::audio_voice_id::AudioVoiceId;
use crate::voice::voice::Voice;

/// Command from the control side, taken by the audio thread before each block. A voice's gain, rate, pan and acoustics
/// go through its slot's parameter block instead.
#[derive(Debug)]
pub(crate) enum MixerCommand {
  /// Voice to place in its slot, built and boxed on the control thread.
  Start(Box<Voice>),
  Stop(AudioVoiceId),
  Pause(AudioVoiceId),
  Resume(AudioVoiceId),
  SetBusGain {
    bus: AudioBus,
    gain: f32,
  },
  SetMasterGain(f32),
  /// Tap that takes the mix from the next block on, replacing the current one, which is returned to be freed.
  SetTap(Box<MixerTap>),
}
