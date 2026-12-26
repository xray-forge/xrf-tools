use std::fmt::Display;

use crate::test_skip::TestSkip;

/// Policy for a GPU test on a host without a device: skip or fail.
pub struct GpuRequirement;

impl GpuRequirement {
  /// Environment variable that makes a missing device a failure, as Windows CI sets it with WARP.
  pub const VARIABLE: &str = "XRF_TEST_REQUIRE_GPU";

  /// Reports why a GPU test without a device skips, or fails it where the run requires one.
  ///
  /// # Panics
  ///
  /// Panics when `XRF_TEST_REQUIRE_GPU` is set to anything but `0`.
  pub fn skip_without_device(reason: impl Display) {
    if std::env::var(Self::VARIABLE).is_ok_and(|value| value != "0") {
      panic!("No GPU, though {} requires one: {reason}", Self::VARIABLE);
    }

    TestSkip::report(reason);
  }
}
