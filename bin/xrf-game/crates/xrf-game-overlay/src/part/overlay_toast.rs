use std::time::{Duration, Instant};

/// A line shown briefly at the work area's bottom, such as the answer of a line the tools ran, while the drawer, whose
/// log keeps every answer, is shut: first line, failure flag and arrival time. Plain data without egui types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverlayToast {
  pub line: String,
  pub is_failed: bool,
  pub at: Instant,
}

impl OverlayToast {
  /// Toast display time.
  pub const LIFE: Duration = Duration::from_secs(4);

  /// Returns whether it still shows at `now`.
  pub fn is_shown(&self, now: Instant) -> bool {
    now.saturating_duration_since(self.at) < Self::LIFE
  }
}
