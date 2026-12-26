use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::decode::sound_format::SoundFormat;

/// State shared by a stream's decoder, the voice reading it and its control.
#[derive(Debug)]
pub(crate) struct StreamShared {
  pub(crate) format: SoundFormat,
  is_looped: AtomicBool,
  /// Set after the last sample is pushed, when the sound ended without looping or the decoder failed.
  is_ended: AtomicBool,
  /// Reason decoding stopped early, written once by the decoder and never read by the audio thread.
  failure: Mutex<Option<String>>,
}

impl StreamShared {
  pub(crate) fn new(format: SoundFormat, is_looped: bool) -> Self {
    Self {
      format,
      is_looped: AtomicBool::new(is_looped),
      is_ended: AtomicBool::new(false),
      failure: Mutex::new(None),
    }
  }

  pub(crate) fn is_looped(&self) -> bool {
    self.is_looped.load(Ordering::Relaxed)
  }

  pub(crate) fn set_looped(&self, is_looped: bool) {
    self.is_looped.store(is_looped, Ordering::Relaxed);
  }

  pub(crate) fn is_ended(&self) -> bool {
    self.is_ended.load(Ordering::Acquire)
  }

  pub(crate) fn end(&self) {
    self.is_ended.store(true, Ordering::Release);
  }

  pub(crate) fn fail(&self, failure: String) {
    *self.failure.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(failure);
    self.end();
  }

  pub(crate) fn get_failure(&self) -> Option<String> {
    self
      .failure
      .lock()
      .unwrap_or_else(|poisoned| poisoned.into_inner())
      .clone()
  }
}
