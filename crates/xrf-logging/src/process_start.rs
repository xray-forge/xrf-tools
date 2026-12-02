use std::sync::LazyLock;
use std::time::{Duration, Instant};

use xrf_utils::wall_clock_millis;

/// Wall clock at the moment the process began, in milliseconds since the epoch.
static STARTED_AT_EPOCH_MILLIS: LazyLock<u64> = LazyLock::new(wall_clock_millis);
/// Monotonic origin every uptime is measured from.
static STARTED_AT: LazyLock<Instant> = LazyLock::new(Instant::now);

/// Process start time, stamped from `main`: the wall clock for dates, the monotonic clock for uptime.
pub struct ProcessStart;

impl ProcessStart {
  /// Stamps the process start.
  pub fn stamp() {
    LazyLock::force(&STARTED_AT_EPOCH_MILLIS);
    LazyLock::force(&STARTED_AT);
  }

  /// Returns the process start in milliseconds since the epoch.
  pub fn get_started_at() -> u64 {
    *STARTED_AT_EPOCH_MILLIS
  }

  /// Returns the process uptime.
  pub fn get_uptime() -> Duration {
    STARTED_AT.elapsed()
  }
}
