use std::ops::{Add, Mul, Sub};

/// One frame of one or two channels: a mono frame carries its sample in both.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StereoFrame {
  pub(crate) left: f32,
  pub(crate) right: f32,
}

impl StereoFrame {
  pub(crate) const SILENCE: Self = Self { left: 0.0, right: 0.0 };

  /// Frame `index` of interleaved `samples` of one or two channels, a mono sample heard in both.
  pub(crate) fn read(samples: &[f32], channels: usize, index: usize) -> Self {
    if channels == 1 {
      let sample: f32 = samples[index];

      Self {
        left: sample,
        right: sample,
      }
    } else {
      Self {
        left: samples[index * 2],
        right: samples[index * 2 + 1],
      }
    }
  }

  /// Writes the frame as frame `index` of interleaved `samples` of one or two channels.
  #[inline]
  pub(crate) fn write(self, samples: &mut [f32], channels: usize, index: usize) {
    if channels == 1 {
      samples[index] = self.left;
    } else {
      samples[index * 2] = self.left;
      samples[index * 2 + 1] = self.right;
    }
  }

  /// [`Self::hermite_sample`] in each channel.
  pub(crate) fn hermite(previous: Self, current: Self, next: Self, after: Self, t: f32) -> Self {
    Self {
      left: Self::hermite_sample(previous.left, current.left, next.left, after.left, t),
      right: Self::hermite_sample(previous.right, current.right, next.right, after.right, t),
    }
  }

  /// The four-point, third-order Hermite curve through `current` and `next` at `t` in `[0, 1)`, steered by the samples
  /// either side: smooth enough for the engines' 22 and 44.1 kHz sounds on a 48 kHz device, cheap enough per voice.
  ///
  /// `T` is one sample or a vector of them, so a frame comes out the same whichever way it is computed.
  #[inline(always)]
  pub(crate) fn hermite_sample<T>(previous: T, current: T, next: T, after: T, t: T) -> T
  where
    T: Copy + Add<Output = T> + Sub<Output = T> + Mul<Output = T> + Mul<f32, Output = T>,
  {
    let slope: T = (next - previous) * 0.5_f32;
    let curve: T = previous - current * 2.5_f32 + next * 2.0_f32 - after * 0.5_f32;
    let cubic: T = (after - previous) * 0.5_f32 + (current - next) * 1.5_f32;

    ((cubic * t + curve) * t + slope) * t + current
  }
}

impl Add for StereoFrame {
  type Output = Self;

  fn add(self, other: Self) -> Self {
    Self {
      left: self.left + other.left,
      right: self.right + other.right,
    }
  }
}

impl Sub for StereoFrame {
  type Output = Self;

  fn sub(self, other: Self) -> Self {
    Self {
      left: self.left - other.left,
      right: self.right - other.right,
    }
  }
}

impl Mul<f32> for StereoFrame {
  type Output = Self;

  fn mul(self, gain: f32) -> Self {
    Self {
      left: self.left * gain,
      right: self.right * gain,
    }
  }
}
