use xrf_math::glam::Vec2;

/// Jitter phases at an unscaled size, the base of `ffxFsr3UpscalerGetJitterPhaseCount`.
const BASE_PHASES: f32 = 8.0;

/// Sample offsets within a pixel for temporally resolved frames: Halton (2, 3), as in `ffxFsr3UpscalerGetJitterOffset`.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TemporalJitter {
  phase: u32,
}

impl TemporalJitter {
  /// Returns the next frame's offset from the pixel centre, in drawn pixels with `y` down.
  ///
  /// The sequence repeats after `ffxFsr3UpscalerGetJitterPhaseCount` phases: eight times the square of `ratio`, the
  /// viewport's side over the drawn one.
  pub(crate) fn next(&mut self, ratio: f32) -> Vec2 {
    let phases: u32 = Self::get_phases(ratio);

    self.phase = (self.phase + 1) % phases;

    Self::at(self.phase)
  }

  /// Returns the offset of a phase from the pixel centre, in pixels.
  pub(crate) fn at(phase: u32) -> Vec2 {
    Vec2::new(Self::halton(phase + 1, 2) - 0.5, Self::halton(phase + 1, 3) - 0.5)
  }

  /// Returns the number of phases for a viewport `ratio` times the drawn side.
  pub(crate) fn get_phases(ratio: f32) -> u32 {
    ((BASE_PHASES * ratio * ratio) as u32).max(1)
  }

  /// Returns the Halton sequence's value for an index and a base, in `[0, 1)`.
  pub(crate) fn halton(index: u32, base: u32) -> f32 {
    let mut fraction: f32 = 1.0;
    let mut result: f32 = 0.0;
    let mut rest: u32 = index;

    while rest > 0 {
      fraction /= base as f32;
      result += fraction * (rest % base) as f32;
      rest /= base;
    }

    result
  }
}
