use xrf_game_devtools::{DevtoolsTable, DevtoolsTableColumn};
use xrf_game_loop::LoopTiming;

use crate::run::timing::game_main_times::GameMainTimes;
use crate::tools::timing::game_tick_times::GameTickTimes;

/// Every view the developer tools give of `GameMainTimes`: the readout line, the graphics panel table and the
/// `timings main` answer, formatted as `GameTickTimes` formats the loop's, so they agree.
pub(crate) struct GameMainTimesText;

impl GameMainTimesText {
  /// Creates the frame readout line of `times`: iteration mean and worst over the last second, build mean and wakeups
  /// per second, such as `Main  0.42 ms · worst  1.30 ms · build  0.90 ms ·  128 wakeups/s`. Each field is a dash
  /// before the first second.
  pub(crate) fn create_readout_line(times: &GameMainTimes) -> String {
    let iteration: Option<&LoopTiming> = times.get_iterations().first();
    let build: Option<&LoopTiming> = times.get_builds().first();

    format!(
      "Main {} ms · worst {} ms · build {} ms · {} wakeups/s",
      GameTickTimes::format_readout(iteration.and_then(|timing| timing.mean)),
      GameTickTimes::format_readout(iteration.and_then(|timing| timing.worst)),
      GameTickTimes::format_readout(build.and_then(|timing| timing.mean)),
      Self::format_rate(times.get_wakeups_per_second(), 4),
    )
  }

  /// Creates the graphics panel table and first `timings main` lines of `times`: iteration and parts, then build and
  /// parts, with latest, mean and worst milliseconds or a dash when unknown. The iteration row adds wakeups per second
  /// and the build row builds per second.
  pub(crate) fn create_table(times: &GameMainTimes) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("part"),
      DevtoolsTableColumn::number("last ms"),
      DevtoolsTableColumn::number("mean ms"),
      DevtoolsTableColumn::number("worst ms"),
      DevtoolsTableColumn::number("per s"),
    ]);

    for (timings, per_second) in [
      (times.get_iterations(), times.get_wakeups_per_second()),
      (times.get_builds(), times.get_builds_per_second()),
    ] {
      for (index, timing) in timings.iter().enumerate() {
        table.push(vec![
          String::from(timing.name),
          GameTickTimes::format_table(timing.last),
          GameTickTimes::format_table(timing.mean),
          GameTickTimes::format_table(timing.worst),
          if index == 0 {
            Self::format_rate(per_second, 0)
          } else {
            String::new()
          },
        ]);
      }
    }

    table
  }

  /// Describes the window the means, worsts and rates of `times` cover: the last second, excluding the event wait, or
  /// that none ran yet.
  pub(crate) fn describe_window(times: &GameMainTimes) -> String {
    if times.get_wakeups_per_second().is_some() || times.get_builds_per_second().is_some() {
      String::from("Over the last second; an iteration's time leaves out its wait for events")
    } else {
      String::from("No second has run yet: means, worsts and rates come once one has")
    }
  }

  /// Returns the `timings main` answer for `times`: table lines, then the window description.
  pub(crate) fn describe(times: &GameMainTimes) -> Vec<String> {
    let mut lines: Vec<String> = Self::create_table(times).format_lines();

    lines.push(Self::describe_window(times));
    lines
  }

  /// Formats `rate` per second as a whole number right-aligned to `width`; a dash for `None`.
  fn format_rate(rate: Option<f64>, width: usize) -> String {
    match rate {
      Some(rate) => format!("{rate:>width$.0}"),
      None => format!("{:>width$}", GameTickTimes::UNREAD),
    }
  }
}
