use serde::Serialize;
use xrf_game_loop::LoopFrame;
use xrf_world::WorldWeatherReport;

use crate::state::game_frame::GameFrame;
use crate::time::game_clock::GameClock;
use crate::weather::game_weather::GameWeather;
use crate::weather::game_weather_shown::GameWeatherShown;

/// What the weather and time panel shows, as an agent reads it: the latest frame's tick, time of day (as a clock shows
/// it and in game seconds since midnight) and factor, the cycle and effect presentation last asked, the level's offered
/// cycles and the game's effects, and the view's weather report as the world serializes it, its mix in `current`, or
/// why there is no report yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameWeatherReading<'a> {
  /// The latest frame's tick, null before the first.
  pub tick: Option<u64>,
  /// The time of day as a clock shows it, null before the first frame.
  pub time_of_day: Option<String>,
  /// The time of day in game seconds since midnight, null before the first frame.
  pub time_of_day_s: Option<f32>,
  /// Game seconds a real second, null before the first frame.
  pub time_factor: Option<f32>,
  /// The cycle last asked to play, null where the level offers none the game has.
  pub cycle: Option<&'a str>,
  /// The effect last asked to play, null where none was, it was stopped or the cycle changed.
  pub effect: Option<&'a str>,
  /// The cycles the level offers.
  pub offered: &'a [String],
  /// The game's effects.
  pub effects: &'a [String],
  /// The view's weather report as the world serializes it, null before the view's first.
  pub report: Option<&'a WorldWeatherReport>,
  /// Why the report is null, null where there is one.
  pub report_absent: Option<&'static str>,
}

impl<'a> GameWeatherReading<'a> {
  /// The reading of what `shown` holds and `weather` asked.
  pub(crate) fn of(shown: &'a GameWeatherShown, weather: &'a GameWeather) -> Self {
    let frame: Option<&LoopFrame<GameFrame>> = shown.frame.as_deref();

    Self {
      tick: frame.map(|frame| frame.tick),
      time_of_day: frame.map(|frame| GameClock::format_time_of_day(frame.state.time_of_day)),
      time_of_day_s: frame.map(|frame| frame.state.time_of_day),
      time_factor: frame.map(|frame| frame.state.time_factor),
      cycle: weather.get_cycle(),
      effect: weather.get_effect(),
      offered: &weather.get_names().offered,
      effects: &weather.get_names().effects,
      report: shown.report.as_ref(),
      report_absent: shown.report.is_none().then_some(GameWeatherShown::UNREPORTED),
    }
  }
}
