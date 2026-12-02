use std::time::Duration;

use xrf_game_config::ConfigReader;
use xrf_game_objects::{StateDigest, StateHasher};

/// Game day clock: start time of day and game seconds per simulated second, from `[alife]` `start_time` and
/// `time_factor`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GameClock {
  /// Seconds since midnight.
  pub start_time: f32,
  /// Game seconds per simulated second.
  pub factor: f32,
}

impl Default for GameClock {
  /// Returns the Call of Pripyat clock: 9:00, ten game seconds per second (`gamedata/configs/alife.ltx`).
  fn default() -> Self {
    Self {
      start_time: 9.0 * 60.0 * 60.0,
      factor: 10.0,
    }
  }
}

impl StateDigest for GameClock {
  fn digest(&self, hasher: &mut StateHasher) {
    let Self { start_time, factor } = self;

    start_time.digest(hasher);
    factor.digest(hasher);
  }
}

impl GameClock {
  /// Seconds in a game day.
  pub const DAY: f32 = 24.0 * 60.0 * 60.0;

  /// Milliseconds in a game day.
  pub const DAY_MILLISECONDS: u32 = 24 * 60 * 60 * 1000;

  /// Returns the start time of day in whole milliseconds since midnight.
  pub fn get_start_milliseconds(&self) -> u64 {
    (f64::from(self.start_time) * 1000.0).round() as u64
  }

  /// Formats `seconds` since midnight as `hh:mm`, wrapping past a day.
  pub fn format_time_of_day(seconds: f32) -> String {
    let minutes: u32 = (seconds.max(0.0) / 60.0) as u32;

    format!("{:02}:{:02}", (minutes / 60) % 24, minutes % 60)
  }

  /// Reads the `[alife]` clock as `CALifeTimeManager::init` does: `start_time` (`hours:minutes:seconds`) and
  /// `time_factor`. A missing or malformed value is an issue and keeps the Call of Pripyat default.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      start_time: section
        .require::<Duration>("start_time")
        .map_or(defaults.start_time, |time| time.as_secs_f32()),
      factor: section.require_or("time_factor", defaults.factor),
    }
  }

  /// Returns seconds since midnight after `elapsed` game seconds since the start.
  pub fn get_time_of_day(&self, elapsed: f64) -> f32 {
    (f64::from(self.start_time) + elapsed).rem_euclid(f64::from(Self::DAY)) as f32
  }
}
