use xrf_math::simd::prelude::*;
use xrf_math::simd::{Level, dispatch};

use crate::mixer::gain_ramp::GainRamp;

/// The gains of the next `runs` times eight frames, worked out eight at once.
#[inline(always)]
fn next_runs<S: Simd>(simd: S, ramp: &mut GainRamp, runs: usize) -> Vec<f32> {
  (0..runs)
    .flat_map(|_| <[f32; 8]>::from(ramp.next_eight(simd)))
    .collect()
}

// The 13 frames end inside a run of eight.
#[test]
fn gives_eight_gains_at_once_as_one_at_a_time_and_lands_on_the_target() {
  for (start, target) in [(0.0, 0.7), (0.9, 0.0), (0.31, 0.32)] {
    let mut one_by_one: GainRamp = GainRamp::new(start);

    one_by_one.set_target(target, 13);

    let mut together: GainRamp = one_by_one;
    let expected: Vec<f32> = (0..24).map(|_| one_by_one.next()).collect();
    let gains: Vec<f32> = dispatch!(Level::new(), simd => next_runs(simd, &mut together, 3));

    assert_eq!(gains, expected, "{start} to {target}");
    assert!(gains[12..].iter().all(|gain| *gain == target));
    assert!(together.is_settled());
  }
}

#[test]
fn skips_to_where_it_would_have_stepped() {
  let mut stepped: GainRamp = GainRamp::new(0.2);

  stepped.set_target(0.9, 480);

  let mut skipped: GainRamp = stepped;

  for _ in 0..137 {
    stepped.next();
  }

  skipped.skip(137);

  assert_eq!(skipped.get_value(), stepped.get_value());
}
