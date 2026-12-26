use xrf_collections::rtrb::Consumer;

use crate::mixer::audio_mixer::AudioMixer;

/// Current holder of the output thread's one mixer: the thread, a stream's callback, or the return ring of a callback
/// the device has not dropped yet.
///
/// A mixer that returns late is taken up on a later check, however late, so audio plays again.
pub(crate) struct OutputMixer {
  /// Mixer while the thread holds it.
  mixer: Option<AudioMixer>,
  /// Return ring of a stream's callback, while the device keeps the mixer past the wait.
  returning: Option<Consumer<AudioMixer>>,
}

impl OutputMixer {
  pub(crate) fn new(mixer: AudioMixer) -> Self {
    Self {
      mixer: Some(mixer),
      returning: None,
    }
  }

  /// Returns the mixer while the thread holds it, to render without a device.
  pub(crate) fn get_mut(&mut self) -> Option<&mut AudioMixer> {
    self.mixer.as_mut()
  }

  /// Lends the mixer to a stream, or returns `None` while a stream or a device still holds it.
  pub(crate) fn lend(&mut self) -> Option<AudioMixer> {
    self.mixer.take()
  }

  /// Takes the result of closing or failing to open a stream: the mixer, or the ring it returns through later. Returns
  /// whether the thread holds the mixer now.
  pub(crate) fn take_back(&mut self, returned: Result<AudioMixer, Consumer<AudioMixer>>) -> bool {
    match returned {
      Ok(mixer) => self.mixer = Some(mixer),
      Err(returning) => self.returning = Some(returning),
    }

    self.mixer.is_some()
  }

  /// Takes a mixer that a device returned late, and returns whether one came.
  pub(crate) fn take_up_late(&mut self) -> bool {
    let Some(mixer) = self.returning.as_mut().and_then(|returning| returning.pop().ok()) else {
      return false;
    };

    self.mixer = Some(mixer);
    self.returning = None;

    true
  }
}
