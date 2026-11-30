use std::time::Instant;

use xrf_game_platform::PlatformEventKind;

/// An event an agent played, delivered to the game once `due` has come.
#[derive(Clone, Debug)]
pub(crate) struct ScheduledInput {
  /// When it falls due.
  pub due: Instant,
  /// The event, as the window would give it.
  pub kind: PlatformEventKind,
}
