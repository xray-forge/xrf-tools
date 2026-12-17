use xrf_math::simd::f32x8;
use xrf_math::simd::prelude::*;

/// A linear gain moved to each new target over a fixed number of frames, so a change never clicks.
///
/// Each frame's gain is worked out from how many are left rather than from the gain before it, so eight can be worked
/// out at once, a run passed over ends where a run heard does, and the last frame lands on the target.
///
/// A gain below zero or not a number is taken as silence, so a bad volume can never put noise on the device.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GainRamp {
  target: f32,
  /// What each frame adds on the way to the target.
  step: f32,
  frames_left: u32,
}

impl GainRamp {
  pub(crate) fn new(value: f32) -> Self {
    Self {
      target: Self::sanitize_gain(value),
      step: 0.0,
      frames_left: 0,
    }
  }

  /// Moves towards `target` over `frames` frames, from wherever the ramp is now; zero frames jumps.
  pub(crate) fn set_target(&mut self, target: f32, frames: u32) {
    let target: f32 = Self::sanitize_gain(target);

    self.step = if frames == 0 {
      0.0
    } else {
      (target - self.get_value()) / frames as f32
    };
    self.target = target;
    self.frames_left = frames;
  }

  pub(crate) fn get_target(&self) -> f32 {
    self.target
  }

  /// The gain the last frame took.
  #[inline]
  pub(crate) fn get_value(&self) -> f32 {
    self.target - self.step * self.frames_left as f32
  }

  fn sanitize_gain(gain: f32) -> f32 {
    if gain.is_finite() { gain.max(0.0) } else { 0.0 }
  }

  /// Whether the ramp has reached its target.
  pub(crate) fn is_settled(&self) -> bool {
    self.frames_left == 0
  }

  /// Whether it stands at silence and stays there.
  pub(crate) fn is_silent(&self) -> bool {
    self.is_settled() && self.target == 0.0
  }

  /// Moves `frames` frames on without reading them.
  pub(crate) fn skip(&mut self, frames: u32) {
    self.frames_left = self.frames_left.saturating_sub(frames);
  }

  /// The gain for the next frame.
  #[inline]
  pub(crate) fn next(&mut self) -> f32 {
    self.skip(1);
    self.get_value()
  }

  /// The gains for the next eight frames, each as [`Self::next`] would give it.
  #[inline(always)]
  pub(crate) fn next_eight<S: Simd>(&mut self, simd: S) -> f32x8<S> {
    let ahead: f32x8<S> = f32x8::from_slice(simd, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    let left: f32x8<S> = (f32x8::splat(simd, self.frames_left as f32) - ahead).max(f32x8::splat(simd, 0.0));

    self.skip(8);

    f32x8::splat(simd, self.target) - left * f32x8::splat(simd, self.step)
  }
}
