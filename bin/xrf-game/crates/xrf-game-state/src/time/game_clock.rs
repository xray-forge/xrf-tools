use std::time::Duration;

use xrf_game_config::ConfigReader;
use xrf_game_serialization::StateSerialize;

/// Game day clock: start time of day and game seconds per simulated second, from `[alife]` `start_time` and
/// `time_factor`.
#[derive(Clone, Copy, Debug, PartialEq, StateSerialize)]
pub struct GameClock {
  /// Seconds since midnight.
  pub(crate) start_time: f32,
  /// Game seconds per simulated second.
  pub(crate) factor: f32,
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

impl GameClock {
  /// Seconds in a game day.
  pub(crate) const DAY: f32 = 24.0 * 60.0 * 60.0;

  /// Milliseconds in a game day.
  pub(crate) const DAY_MILLISECONDS: u32 = 24 * 60 * 60 * 1000;

  /// Returns the start time of day in whole milliseconds since midnight.
  pub(crate) fn get_start_milliseconds(&self) -> u64 {
    (f64::from(self.start_time) * 1000.0).round() as u64
  }

  /// Formats `seconds` since midnight as `hh:mm`, wrapping past a day.
  pub fn format_time_of_day(seconds: f32) -> String {
    let minutes: u32 = (seconds.max(0.0) / 60.0) as u32;

    format!("{:02}:{:02}", (minutes / 60) % 24, minutes % 60)
  }

  /// Reads `start_time` (`hours:minutes:seconds`) and `time_factor` of `[alife]`, as `CALifeTimeManager::init` does.
  ///
  /// A missing or malformed value keeps the Call of Pripyat default and adds an issue.
  pub(crate) fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let defaults: Self = Self::default();

    Self {
      start_time: section
        .require::<Duration>("start_time")
        .map_or(defaults.start_time, |time| time.as_secs_f32()),
      factor: section.require_or("time_factor", defaults.factor),
    }
  }

  /// Returns the time of day in seconds since midnight, `elapsed` game seconds after the start.
  pub(crate) fn get_time_of_day(&self, elapsed: f64) -> f32 {
    (f64::from(self.start_time) + elapsed).rem_euclid(f64::from(Self::DAY)) as f32
  }
}
