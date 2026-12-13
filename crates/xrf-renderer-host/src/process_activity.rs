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

/// Keeps the process running at full pace while held, as work nobody watches but whose results are awaited needs: on
/// macOS an activity of the process, user-initiated and latency-critical, so App Nap does not throttle the timers and
/// CPU of an application whose windows are all covered, though the system may still sleep when idle; nothing
/// elsewhere. Ended when dropped.
pub struct ProcessActivity {
  #[cfg(target_os = "macos")]
  activity: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl ProcessActivity {
  /// Begins the activity, `reason` saying why for the system's diagnostics.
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
    // SAFETY: the activity is the one `beginActivityWithOptions:reason:` answered, ended once, here.
    unsafe { NSProcessInfo::processInfo().endActivity(&self.activity) };
  }
}
