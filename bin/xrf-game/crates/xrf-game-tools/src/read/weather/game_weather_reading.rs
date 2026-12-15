use serde::Serialize;
use xrf_game_loop::LoopFrame;
use xrf_game_presentation::{GameWeather, GameWeatherReportReading};
use xrf_game_state::{GameClock, GameFrame};

use crate::read::weather::game_weather_shown::GameWeatherShown;

/// Weather and time panel as agents read it: latest frame tick, time of day and factor, cycle and effect last asked,
/// offered cycles and game effects, and the view weather report with its mix in `current`, or why there is none yet.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameWeatherReading<'a> {
  /// Latest frame tick; null before the first.
  pub(crate) tick: Option<u64>,
  /// Time of day as a clock shows it; null before the first frame.
  pub(crate) time_of_day: Option<String>,
  /// Time of day in game seconds since midnight; null before the first frame.
  pub(crate) time_of_day_s: Option<f32>,
  /// Game seconds per real second; null before the first frame.
  pub(crate) time_factor: Option<f32>,
  /// Cycle last asked to play; null where the game has no cycle.
  pub(crate) cycle: Option<&'a str>,
  /// Effect last asked to play; null when none was, it was stopped or the cycle changed.
  pub(crate) effect: Option<&'a str>,
  /// Cycles the level offers.
  pub(crate) offered: &'a [String],
  /// Game weather effects.
  pub(crate) effects: &'a [String],
  /// View weather report, its times named with their units; null before the first.
  pub(crate) report: Option<GameWeatherReportReading<'a>>,
  /// Reason the report is null; null when there is one.
  pub(crate) report_absent: Option<&'static str>,
}

impl<'a> GameWeatherReading<'a> {
  /// Creates the reading of `shown` and `weather`.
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
      report: shown.report.as_ref().map(GameWeatherReportReading::of),
      report_absent: shown.report.is_none().then_some(GameWeatherShown::UNREPORTED),
    }
  }
}
