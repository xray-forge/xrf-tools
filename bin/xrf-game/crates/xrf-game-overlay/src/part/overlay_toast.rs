use std::time::{Duration, Instant};

/// Line shown briefly at the bottom of the work area while the drawer is shut, such as a command's answer.
///
/// It is plain data without egui types.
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
