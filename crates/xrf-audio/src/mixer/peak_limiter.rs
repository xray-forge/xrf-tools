/// Holds stereo pairs within full scale: a pair that would pass it takes the gain of both channels down at once, and
/// the gain comes back to one exponentially, so a loud mix is turned down for a moment rather than clipped.
///
/// It looks nowhere ahead, so it delays nothing. While nothing passes full scale and the gain stands at one, samples
/// leave bit for bit as they came. A sample that is not a finite number moves no gain and leaves as silence.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PeakLimiter {
  /// How far under one the gain stands.
  reduction: f32,
  /// The share of the reduction left a frame later.
  decay: f32,
}

impl PeakLimiter {
  /// Seconds the gain takes to come back all but 1/e of the way. A 50 Hz tone half again past full scale keeps 1.3%
  /// distortion against the clip's 15%, and a quiet sound after it is back within a decibel in about 110 ms: half the
  /// time doubles the distortion, and twice it leaves the quiet sound down for twice as long.
  const RELEASE_SECONDS: f64 = 0.1;

  /// The reduction taken as none, under a thousandth of a decibel, so the gain lands on one.
  const LEAST_REDUCTION: f32 = 1.0 / 65_536.0;

  pub(crate) fn new(rate: u32) -> Self {
    Self {
      reduction: 0.0,
      decay: Self::get_decay(rate),
    }
  }

  /// Releases at `rate` frames a second from the next frame, the gain kept where it stands.
  pub(crate) fn set_rate(&mut self, rate: u32) {
    self.decay = Self::get_decay(rate);
  }

  /// Limits `block`, interleaved stereo pairs that follow those of the last call.
  pub(crate) fn apply(&mut self, block: &mut [f32]) {
    // Every sample is looked at, with no early way out, so the loop runs several at a time.
    if self.reduction == 0.0 && block.iter().fold(true, |is_within, it| is_within & (it.abs() <= 1.0)) {
      return;
    }

    for pair in block.as_chunks_mut::<2>().0 {
      let [left, right]: [f32; 2] = pair.map(|sample| if sample.is_finite() { sample } else { 0.0 });
      let gain: f32 = self.next(left.abs().max(right.abs()));

      *pair = [left * gain, right * gain];
    }
  }

  /// The gain for the next frame, whose louder sample is `peak`.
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
