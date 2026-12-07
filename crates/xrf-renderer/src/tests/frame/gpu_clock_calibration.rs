use std::time::{Duration, Instant};

use crate::frame::timing::span::gpu_clock_calibration::GpuClockCalibration;

fn calibrated_at(at: Instant) -> GpuClockCalibration {
  GpuClockCalibration {
    tick: 10_000_000,
    at,
    frequency: 10_000_000,
  }
}

#[test]
fn places_a_gpu_tick_on_the_cpu_clock_before_and_after_its_calibration() {
  let at: Instant = Instant::now() + Duration::from_secs(1);
  let calibration: GpuClockCalibration = calibrated_at(at);

  // Ten million ticks a second: 25,000 ticks are 2.5 ms.
  assert_eq!(
    calibration.get_instant(10_025_000),
    Some(at + Duration::from_micros(2500))
  );
  assert_eq!(
    calibration.get_instant(9_975_000),
    Some(at - Duration::from_micros(2500))
  );
}

#[test]
fn takes_stamps_only_at_the_rate_it_calibrated() {
  let calibration: GpuClockCalibration = calibrated_at(Instant::now());

  // A tick of a ten-thousandth of a millisecond, as the queue reads the raw stamps.
  assert!(calibration.is_ticking_at(0.0001));
  // Stamps wgpu normalised to nanoseconds.
  assert!(!calibration.is_ticking_at(0.000_001));
}
