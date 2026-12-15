use std::time::Instant;

use xrf_game_platform::PlatformEventKind;

/// Agent event delivered once `due` comes.
#[derive(Clone, Debug)]
pub(crate) struct ScheduledInput {
  /// Due time.
  pub(crate) due: Instant,
  /// Window event.
  pub(crate) kind: PlatformEventKind,
}
