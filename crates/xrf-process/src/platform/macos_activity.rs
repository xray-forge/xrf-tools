#![expect(
  unsafe_code,
  reason = "ends the process activity it began, which Foundation takes as unchecked"
)]

use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

/// Activity as macOS holds it: user-initiated and latency-critical, so App Nap leaves the process alone.
pub(crate) struct PlatformActivity {
  activity: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl PlatformActivity {
  pub(crate) fn begin(reason: &str) -> Self {
    let options: NSActivityOptions =
      NSActivityOptions::UserInitiatedAllowingIdleSystemSleep | NSActivityOptions::LatencyCritical;

    Self {
      activity: NSProcessInfo::processInfo().beginActivityWithOptions_reason(options, &NSString::from_str(reason)),
    }
  }
}

impl Drop for PlatformActivity {
  fn drop(&mut self) {
    // SAFETY: the activity is the one `beginActivityWithOptions:reason:` returned, ended once, here.
    unsafe { NSProcessInfo::processInfo().endActivity(&self.activity) };
  }
}
