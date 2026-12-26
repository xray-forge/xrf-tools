use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::mixer::tap::audio_tap_end::AudioTapEnd;

/// State shared by a tap's two ends, written by the audio thread without a lock: the rate of its blocks, the number
/// dropped, and the mixer's new rate once the stream ended.
#[derive(Debug, Default)]
pub(crate) struct TapShared {
  rate: AtomicU32,
  dropped: AtomicU64,
  /// New rate of the mixer when it ended the stream; zero while the stream runs.
  ended_at_rate: AtomicU32,
}

impl TapShared {
  pub(crate) fn get_rate(&self) -> u32 {
    self.rate.load(Ordering::Acquire)
  }

  pub(crate) fn set_rate(&self, rate: u32) {
    self.rate.store(rate, Ordering::Release);
  }

  pub(crate) fn get_dropped(&self) -> u64 {
    self.dropped.load(Ordering::Relaxed)
  }

  pub(crate) fn add_dropped(&self) {
    self.dropped.fetch_add(1, Ordering::Relaxed);
  }

  /// Returns why the stream ended; every block before that has been pushed.
  pub(crate) fn get_end(&self) -> Option<AudioTapEnd> {
    match self.ended_at_rate.load(Ordering::Acquire) {
      0 => None,
      to => Some(AudioTapEnd::RateChanged {
        from: self.get_rate(),
        to,
      }),
    }
  }

  /// Ends the stream because the mixer continues at `rate`.
  pub(crate) fn end_at_rate(&self, rate: u32) {
    self.ended_at_rate.store(rate.max(1), Ordering::Release);
  }
}
