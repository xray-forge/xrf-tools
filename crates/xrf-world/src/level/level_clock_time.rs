use std::time::{Duration, Instant};

/// Where a level's clock stands at a frame ([`LevelClock`]).
///
/// [`LevelClock`]: crate::level::level_clock::LevelClock
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LevelClockTime {
  /// The level's first frame, on the frames' clock.
  pub opened: Instant,
  /// How long the level has played.
  pub level: Duration,
  /// How far the frames' clock has run past the level's since that first frame.
  pub behind: Duration,
}
