use std::time::{Duration, Instant};

/// Failed start with its reason and retry time.
///
/// The wait doubles with each failure for the same reason, up to `LONGEST`.
#[derive(Debug)]
pub(crate) struct RetryBackoff {
  reason: String,
  failed: Instant,
  wait: Duration,
}

impl RetryBackoff {
  /// Wait after a first failure or one with a new reason.
  pub(crate) const FIRST: Duration = Duration::from_secs(2);
  /// Longest wait between tries.
  pub(crate) const LONGEST: Duration = Duration::from_secs(64);

  pub(crate) fn new(reason: String) -> Self {
    Self {
      reason,
      failed: Instant::now(),
      wait: Self::FIRST,
    }
  }

  /// Creates the backoff of a failure for `reason` whose first wait is `wait`.
  pub(crate) fn waiting(reason: String, wait: Duration) -> Self {
    Self {
      wait,
      ..Self::new(reason)
    }
  }

  /// Records another failure, doubling the wait for the same reason and resetting it for a new one; returns whether the
  /// reason is new.
  pub(crate) fn fail(&mut self, reason: String) -> bool {
    let is_new: bool = reason != self.reason;

    self.wait = if is_new {
      Self::FIRST
    } else {
      (self.wait * 2).min(Self::LONGEST)
    };
    self.reason = reason;
    self.failed = Instant::now();

    is_new
  }

  /// Returns the reason of the last failure.
  pub(crate) fn get_reason(&self) -> &str {
    &self.reason
  }

  /// Returns whether the wait since the last failure is over.
  pub(crate) fn is_due(&self) -> bool {
    self.failed.elapsed() >= self.wait
  }

  #[cfg(test)]
  pub(crate) fn get_wait(&self) -> Duration {
    self.wait
  }
}
