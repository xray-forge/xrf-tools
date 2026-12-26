/// Limiter that keeps stereo pairs within full scale. A pair that would exceed it lowers the gain of both channels at
/// once, and the gain returns to one exponentially.
///
/// It has no look-ahead, so it adds no delay. While the input stays within full scale and the gain is one, samples pass
/// bit for bit. A non-finite sample becomes silence and does not change the gain.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PeakLimiter {
  /// Distance of the gain below one.
  reduction: f32,
  /// Share of the reduction left after one frame.
  decay: f32,
}

impl PeakLimiter {
  /// Time constant of the gain's return, in seconds.
  ///
  /// A 50 Hz tone 1.5 times past full scale keeps 1.3% distortion against 15% when clipped, and a quiet sound after it
  /// is back within a decibel in about 110 ms. Half the time doubles the distortion; twice the time holds the quiet
  /// sound down for twice as long.
  const RELEASE_SECONDS: f64 = 0.1;

  /// Reduction treated as zero, under a thousandth of a decibel, so the gain lands on one.
  const LEAST_REDUCTION: f32 = 1.0 / 65_536.0;

  pub(crate) fn new(rate: u32) -> Self {
    Self {
      reduction: 0.0,
      decay: Self::get_decay(rate),
    }
  }

  /// Sets the release for `rate` frames a second and keeps the current gain.
  pub(crate) fn set_rate(&mut self, rate: u32) {
    self.decay = Self::get_decay(rate);
  }

  /// Limits `block`, interleaved stereo pairs that continue the last call's.
  pub(crate) fn apply(&mut self, block: &mut [f32]) {
    // Checks every sample without an early exit, so the loop vectorizes.
    if self.reduction == 0.0 && block.iter().fold(true, |is_within, it| is_within & (it.abs() <= 1.0)) {
      return;
    }

    for pair in block.as_chunks_mut::<2>().0 {
      let [left, right]: [f32; 2] = pair.map(|sample| if sample.is_finite() { sample } else { 0.0 });
      let gain: f32 = self.next(left.abs().max(right.abs()));

      *pair = [left * gain, right * gain];
    }
  }

  /// Returns the gain of the next frame, whose louder sample is `peak`.
  #[inline]
  fn next(&mut self, peak: f32) -> f32 {
    self.reduction *= self.decay;

    if self.reduction < Self::LEAST_REDUCTION {
      self.reduction = 0.0;
    }

    let gain: f32 = 1.0 - self.reduction;

    if peak * gain <= 1.0 {
      return gain;
    }

    let gain: f32 = peak.recip();

    self.reduction = 1.0 - gain;
    gain
  }

  fn get_decay(rate: u32) -> f32 {
    (-1.0 / (Self::RELEASE_SECONDS * f64::from(rate))).exp() as f32
  }
}
