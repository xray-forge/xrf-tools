use xrf_game_state::GameClock;
use xrf_world::WorldWeatherReport;

/// Text of the weather report for the console's `weather` and the weather panel.
pub struct GameWeatherReportText;

impl GameWeatherReportText {
  /// Returns the lines of `report`: the time of day, the blended keyframes with their factor, and the playing effect.
  pub fn describe(report: &WorldWeatherReport) -> Vec<String> {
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
