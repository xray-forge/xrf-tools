use std::sync::Arc;
use std::time::Duration;

use crate::decode::sound_format::SoundFormat;
use crate::decode::stream::stream_shared::StreamShared;

/// Control side's handle to a stream a voice plays.
#[derive(Clone, Debug)]
pub struct StreamControl {
  shared: Arc<StreamShared>,
}

impl StreamControl {
  pub(crate) fn new(shared: Arc<StreamShared>) -> Self {
    Self { shared }
  }

  /// Sets whether the stream repeats, from the next time the decoder reaches the end.
  pub fn set_looped(&self, is_looped: bool) {
    self.shared.set_looped(is_looped);
  }

  pub fn is_looped(&self) -> bool {
    self.shared.is_looped()
  }

  /// Returns why decoding stopped before the sound's end, or `None` when it did not.
  pub fn get_failure(&self) -> Option<String> {
    self.shared.get_failure()
  }

  /// Returns whether decoding stopped, because the sound ended without looping or the decoder failed.
  pub fn is_ended(&self) -> bool {
    self.shared.is_ended()
  }

  pub fn get_format(&self) -> SoundFormat {
    self.shared.format
  }

  pub fn get_duration(&self) -> Duration {
    self.shared.format.get_duration()
  }
}
