use std::time::{Duration, Instant};

/// Answer of a menu bar or panel console line, shown briefly at the work area's bottom while the drawer, whose log
/// keeps all answers, is closed: first line, failure flag and arrival time. Plain data without egui types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeveloperToast {
  pub line: String,
  pub is_failed: bool,
  pub at: Instant,
}

impl DeveloperToast {
  /// Toast display time.
  pub const LIFE: Duration = Duration::from_secs(4);

  /// Returns whether it still shows at `now`.
  pub fn is_shown(&self, now: Instant) -> bool {
    now.saturating_duration_since(self.at) < Self::LIFE
  }
}
