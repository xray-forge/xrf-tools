use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch, f32x8, f64x4};

use crate::alignment::BumpAlignment;

/// The sums Pearson's correlation of two fields is made of, at each of a comparison's shifts of the second.
///
/// Each shift's sums are added to texel by texel in order, so they hold what summing at that shift alone gives.
pub(super) struct BumpCorrelationSums {
  first_mean: f64,
  second_mean: f64,
  first_variance: f64,
  covariances: [f64; BumpAlignment::SHIFTS],
  second_variances: [f64; BumpAlignment::SHIFTS],
}

impl BumpCorrelationSums {
  pub(super) fn new(first_mean: f64, second_mean: f64) -> Self {
    Self {
      first_mean,
      second_mean,
      first_variance: 0.0,
      covariances: [0.0; BumpAlignment::SHIFTS],
      second_variances: [0.0; BumpAlignment::SHIFTS],
    }
  }

  /// Adds a row of the first field, `shifted` being what each shift reads of the second beside each of its texels.
  pub(super) fn add_row(&mut self, row: &[f32], shifted: &[[f32; BumpAlignment::SHIFTS]]) {
    dispatch!(Level::new(), simd => self.add_row_with(simd, row, shifted));
  }

  /// The correlation at `shift`; `None` where either field's variance is under `spread`, as good as constant.
  pub(super) fn get_correlation(&self, shift: usize, spread: f64) -> Option<f64> {
    if self.first_variance < spread || self.second_variances[shift] < spread {
      return None;
    }

    Some(self.covariances[shift] / (self.first_variance * self.second_variances[shift]).sqrt())
  }

  /// The tile as it lies is summed by itself, the shifts measuring chance side by side.
  ///
  /// - What: the eight shifts are the lanes, not eight texels of one shift. Each sum still takes its texels one by one,
  ///   so it rounds as a plain loop over that shift does; adding texels up in lanes would change the last bits. `f64`
  ///   sums take two vectors of four, a low and a high half.
  /// - Why: each addition waits for the one before it, so one sum alone leaves the processor idle. Eight that do not
  ///   depend on each other fill that wait, and the first field's value is read once for all.
  /// - Gain: with the edges' vectors, a comparison takes two fifths less time on an M3 Pro, with the same bits.
  #[inline(always)]
  fn add_row_with<S: Simd>(&mut self, simd: S, row: &[f32], shifted: &[[f32; BumpAlignment::SHIFTS]]) {
    const {
      assert!(BumpAlignment::CHANCE_SHIFTS == 8, "two vectors hold the chance shifts");
    }

    let load = |sums: &[f64; BumpAlignment::SHIFTS]| {
      [
        f64x4::from_slice(simd, &sums[1..5]),
        f64x4::from_slice(simd, &sums[5..9]),
      ]
    };
    let mean: f64x4<S> = f64x4::splat(simd, self.second_mean);
    let [mut covariances_low, mut covariances_high]: [f64x4<S>; 2] = load(&self.covariances);
    let [mut variances_low, mut variances_high]: [f64x4<S>; 2] = load(&self.second_variances);

    for (value, shifted) in row.iter().zip(shifted) {
      let first: f64 = f64::from(*value) - self.first_mean;
      let aligned: f64 = f64::from(shifted[0]) - self.second_mean;

      self.first_variance += first * first;
      self.covariances[0] += first * aligned;
      self.second_variances[0] += aligned * aligned;

      let first: f64x4<S> = f64x4::splat(simd, first);
      let (low, high) = simd.widen_f32x8(f32x8::from_slice(simd, &shifted[1..]));
      let (low, high) = (low - mean, high - mean);

      covariances_low += first * low;
      covariances_high += first * high;
      variances_low += low * low;
      variances_high += high * high;
    }

    covariances_low.store_slice(&mut self.covariances[1..5]);
    covariances_high.store_slice(&mut self.covariances[5..9]);
    variances_low.store_slice(&mut self.second_variances[1..5]);
    variances_high.store_slice(&mut self.second_variances[5..9]);
  }
}
