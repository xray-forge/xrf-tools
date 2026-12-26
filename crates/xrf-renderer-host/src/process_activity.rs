#![cfg_attr(
  target_os = "macos",
  expect(
    unsafe_code,
    reason = "ends the macOS process activity it began, which AppKit takes as unchecked"
  )
)]

#[cfg(target_os = "macos")]
use objc2::rc::Retained;
#[cfg(target_os = "macos")]
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

/// Activity that keeps the process at full speed until it is dropped, for unwatched work whose results are awaited.
///
/// On macOS it is a user-initiated, latency-critical process activity, so App Nap does not throttle timers and CPU
/// while every window is covered. The system may still sleep when idle. On other platforms it does nothing.
pub struct ProcessActivity {
  #[cfg(target_os = "macos")]
  activity: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl ProcessActivity {
  /// Begins the activity; `reason` appears in the system's diagnostics.
  pub fn hold(reason: &str) -> Self {
    #[cfg(target_os = "macos")]
    {
      let options: NSActivityOptions =
        NSActivityOptions::UserInitiatedAllowingIdleSystemSleep | NSActivityOptions::LatencyCritical;

      Self {
        activity: NSProcessInfo::processInfo().beginActivityWithOptions_reason(options, &NSString::from_str(reason)),
      }
    }

    #[cfg(not(target_os = "macos"))]
    {
      let _ = reason;

      Self {}
    }
  }
}

#[cfg(target_os = "macos")]
impl Drop for ProcessActivity {
  fn drop(&mut self) {
    // SAFETY: the activity is the one `beginActivityWithOptions:reason:` returned, ended once, here.
    unsafe { NSProcessInfo::processInfo().endActivity(&self.activity) };
  }
}
