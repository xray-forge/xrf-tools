use crate::platform::PlatformActivity;

/// Activity that keeps the process at full speed until it is dropped, for unwatched work whose results are awaited.
///
/// macOS otherwise throttles the timers and CPU of a process whose every window is covered (App Nap). Other systems do
/// not, so there it does nothing. The system may still sleep when idle.
#[must_use = "the process may be throttled again once the activity is dropped"]
pub struct ProcessActivity {
  _activity: PlatformActivity,
}

impl ProcessActivity {
  /// Begins the activity; `reason` appears in the system's diagnostics.
  pub fn hold(reason: &str) -> Self {
    Self {
      _activity: PlatformActivity::begin(reason),
    }
  }
}
