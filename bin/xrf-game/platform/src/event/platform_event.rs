use std::time::Duration;

use crate::event::platform_event_kind::PlatformEventKind;

/// Window or device event with its timestamp.
#[derive(Clone, Debug, PartialEq)]
pub struct PlatformEvent {
  /// Time on SDL's clock since platform start, finer than the wait that read it.
  pub at: Duration,
  pub kind: PlatformEventKind,
}
