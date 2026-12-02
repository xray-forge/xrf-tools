use xrf_world::WorldWeatherReport;

use crate::time::game_clock::GameClock;

/// Weather report text, as console `weather` and the weather panel show it.
pub(crate) struct GameWeatherReportText;

impl GameWeatherReportText {
  /// Returns the lines for `report`: time of day, blended keyframes and blend factor, and the playing effect.
  pub(crate) fn describe(report: &WorldWeatherReport) -> Vec<String> {
    let mut lines: Vec<String> = vec![format!(
      "At {}, between the keyframes of {} and {}, {:.0} % of the way",
      GameClock::format_time_of_day(report.time),
      GameClock::format_time_of_day(report.between[0]),
      GameClock::format_time_of_day(report.between[1]),
      report.weight * 100.0
    )];

    if let Some(effect) = &report.effect {
      lines.push(format!(
        "Effect {} playing, {:.0} s left",
        effect.name, effect.remaining
      ));
    }

    lines
  }
}
