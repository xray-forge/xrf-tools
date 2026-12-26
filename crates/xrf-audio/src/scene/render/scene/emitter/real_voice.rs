use crate::decode::stream::stream_control::StreamControl;
use crate::voice::audio_voice_id::AudioVoiceId;

/// Voice held by an emitter, with the control of its stream and its expected position.
///
/// The position is computed from the voice's first source frame and every rate it was set to, Doppler shift included.
pub(crate) struct RealVoice {
  pub(crate) id: AudioVoiceId,
  pub(crate) stream: Option<StreamControl>,
  /// Source frame due at mixer frame `reckoned_at`, not wrapped at the loop seam.
  pub(crate) due: f64,
  pub(crate) reckoned_at: u64,
  /// Playback rate: the emitter's speed times its Doppler shift.
  pub(crate) rate: f32,
  /// Whether the acoustics place the voice.
  pub(crate) is_spatial: bool,
}

impl RealVoice {
  /// Returns the source frame due at `mixer_frame`, for a sound at `sample_rate` in a mixer at `mixer_rate`. A mixer
  /// frame before the voice's start gives its first frame.
  pub(crate) fn get_due(&self, mixer_frame: u64, sample_rate: u32, mixer_rate: u32) -> f64 {
    let played: u64 = mixer_frame.saturating_sub(self.reckoned_at);

    self.due + played as f64 * f64::from(sample_rate) * f64::from(self.rate) / f64::from(mixer_rate.max(1))
  }

  /// Sets `rate` from `mixer_frame` on, keeping the position reached by then.
  pub(crate) fn reckon(&mut self, mixer_frame: u64, sample_rate: u32, mixer_rate: u32, rate: f32) {
    if mixer_frame > self.reckoned_at {
      self.due = self.get_due(mixer_frame, sample_rate, mixer_rate);
      self.reckoned_at = mixer_frame;
    }

    self.rate = rate;
  }
}
