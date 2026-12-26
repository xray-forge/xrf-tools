use xrf_collections::rtrb::Consumer;

use crate::mixer::audio_mixer::AudioMixer;

/// Failure to open a stream, with the mixer, or with the ring the callback returns it through later when the device
/// keeps it past the wait.
pub(crate) struct OpenFailure {
  pub(crate) mixer: Result<AudioMixer, Consumer<AudioMixer>>,
  pub(crate) message: String,
}
