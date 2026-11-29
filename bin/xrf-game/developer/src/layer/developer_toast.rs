use std::time::{Duration, Instant};

/// The answer of a console line the bar or a panel ran, shown for a while at the bottom of the room while the drawer,
/// whose log keeps every answer, is shut: its first line, whether the line failed, and when it came. Plain data, no egui
/// type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeveloperToast {
  pub line: String,
  pub is_failed: bool,
  pub at: Instant,
}

impl DeveloperToast {
  /// How long a toast shows.
  pub const LIFE: Duration = Duration::from_secs(4);

  /// Whether it still shows at `now`.
  pub fn is_shown(&self, now: Instant) -> bool {
    now.saturating_duration_since(self.at) < Self::LIFE
  }
}
