use std::time::{Duration, Instant};

/// Time of a level's clock at a frame ([`LevelClock`]).
///
/// [`LevelClock`]: crate::level::level_clock::LevelClock
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct LevelClockTime {
  /// First frame of the level, on the frames' clock.
  pub opened: Instant,
  /// Time the level has played.
  pub level: Duration,
  /// Delay of the level's clock behind the frames' clock since that first frame.
  pub behind: Duration,
}
