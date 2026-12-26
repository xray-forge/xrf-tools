use std::time::{Duration, Instant};

/// Playback time of the mixer's frames: `frame` was handed to the device at `at` and plays `latency` later, and every
/// other frame is spaced from it at the rate.
///
/// A recording places video present times on the same line.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AudioClockAnchor {
  pub frame: u64,
  pub at: Instant,
  pub latency: Duration,
}

impl AudioClockAnchor {
  /// Returns the time mixer frame `frame` plays, at `rate` frames a second.
  pub fn get_instant(&self, frame: u64, rate: u32) -> Instant {
    let plays: Instant = self.at + self.latency;
    let rate: f64 = f64::from(rate.max(1));

    if frame >= self.frame {
      plays + Duration::from_secs_f64((frame - self.frame) as f64 / rate)
    } else {
      plays
        .checked_sub(Duration::from_secs_f64((self.frame - frame) as f64 / rate))
        .unwrap_or(plays)
    }
  }

  /// Returns the mixer frame that plays at `instant`, at `rate` frames a second, or frame zero for an earlier instant.
  pub fn get_frame(&self, instant: Instant, rate: u32) -> u64 {
    let plays: Instant = self.at + self.latency;
    let rate: f64 = f64::from(rate.max(1));

    if instant >= plays {
      self.frame + (instant.duration_since(plays).as_secs_f64() * rate).round() as u64
    } else {
      self
        .frame
        .saturating_sub((plays.duration_since(instant).as_secs_f64() * rate).round() as u64)
    }
  }
}
