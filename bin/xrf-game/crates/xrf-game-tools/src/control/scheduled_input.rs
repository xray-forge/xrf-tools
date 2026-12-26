use std::time::Instant;

use xrf_game_platform::PlatformEventKind;

/// Agent's input event, delivered at `due`.
#[derive(Clone, Debug)]
pub(crate) struct ScheduledInput {
  /// Due time.
  pub(crate) due: Instant,
  /// Window event.
  pub(crate) kind: PlatformEventKind,
}
