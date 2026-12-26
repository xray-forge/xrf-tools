use xrf_math::simd::f32x8;
use xrf_math::simd::prelude::*;

/// Linear gain that moves to each new target over a fixed number of frames, so a change never clicks.
///
/// Each frame's gain comes from the number of frames left rather than from the previous gain. Eight can then be
/// computed at once, skipped frames end where rendered ones do, and the last frame lands on the target.
///
/// A negative or non-finite gain counts as silence, so a bad volume never puts noise on the device.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GainRamp {
  target: f32,
  /// Change of gain per frame on the way to the target.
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

  /// Ramps from the current gain to `target` over `frames` frames; zero frames jump.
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

  /// Returns the gain of the last frame.
  #[inline]
  pub(crate) fn get_value(&self) -> f32 {
    self.target - self.step * self.frames_left as f32
  }

  fn sanitize_gain(gain: f32) -> f32 {
    if gain.is_finite() { gain.max(0.0) } else { 0.0 }
  }

  /// Returns whether the ramp has reached its target.
  pub(crate) fn is_settled(&self) -> bool {
    self.frames_left == 0
  }

  /// Returns whether the gain is zero and stays there.
  pub(crate) fn is_silent(&self) -> bool {
    self.is_settled() && self.target == 0.0
  }

  /// Advances `frames` frames without reading them.
  pub(crate) fn skip(&mut self, frames: u32) {
    self.frames_left = self.frames_left.saturating_sub(frames);
  }

  /// Returns the gain of the next frame.
  #[inline]
  pub(crate) fn next(&mut self) -> f32 {
    self.skip(1);
    self.get_value()
  }

  /// Returns the gains of the next eight frames, each equal to what [`Self::next`] would give.
  #[inline(always)]
  pub(crate) fn next_eight<S: Simd>(&mut self, simd: S) -> f32x8<S> {
    let ahead: f32x8<S> = f32x8::from_slice(simd, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
    let left: f32x8<S> = (f32x8::splat(simd, self.frames_left as f32) - ahead).max(f32x8::splat(simd, 0.0));

    self.skip(8);

    f32x8::splat(simd, self.target) - left * f32x8::splat(simd, self.step)
  }
}
