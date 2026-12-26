use std::time::Duration;

use xrf_game_devtools::{DevtoolsTable, DevtoolsTableColumn};
use xrf_game_loop::{GameLoop, LoopTiming, LoopTimings};
use xrf_game_state::GameState;

/// Loop tick costs as the loop publishes them (`LoopSnapshots::get_timings`), with their text.
///
/// Spans are the whole tick, the step, each system and the frame assembly, with latest, mean and worst over the last
/// second, and lateness. The readout, graphics panel, `timings tick` and the status field `loop` all use this type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameTickTimes {
  timings: LoopTimings,
}

impl GameTickTimes {
  /// Placeholder for an unknown figure.
  pub(crate) const UNREAD: &'static str = "-";

  /// Reads the tick times `game_loop` last published.
  pub(crate) fn read(game_loop: &GameLoop<GameState>) -> Self {
    Self::of(game_loop.get_snapshots().get_timings())
  }

  /// Creates the tick times from `timings`.
  pub(crate) fn of(timings: LoopTimings) -> Self {
    Self { timings }
  }

  /// Returns the published figures, for the status reading.
  pub(crate) fn get_timings(&self) -> &LoopTimings {
    &self.timings
  }

  /// Formats the readout line, such as `Loop 0.42 ms · worst 1.30 ms · late 0.90 ms`.
  ///
  /// It shows the tick's mean and worst, the worst lateness and, when there are any, the count of late ticks. Each
  /// figure is a dash before the first second of ticks.
  pub(crate) fn create_readout_line(&self) -> String {
    let tick: Option<&LoopTiming> = self.timings.find(LoopTimings::TICK);
    let late: String = self
      .timings
      .late_ticks
      .filter(|late| *late > 0)
      .map_or_else(String::new, |late| format!(" · {late} late"));

    format!(
      "Loop {} ms · worst {} ms · late {} ms{late}",
      Self::format_readout(tick.and_then(|tick| tick.mean)),
      Self::format_readout(tick.and_then(|tick| tick.worst)),
      Self::format_readout(self.timings.lateness.worst),
    )
  }

  /// Creates the table for the graphics panel and `timings tick`: latest, mean and worst milliseconds per span, then
  /// lateness, with a dash when unknown.
  pub(crate) fn create_table(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("span"),
      DevtoolsTableColumn::number("last ms"),
      DevtoolsTableColumn::number("mean ms"),
      DevtoolsTableColumn::number("worst ms"),
    ]);

    for timing in self.timings.spans.iter().chain(std::iter::once(&self.timings.lateness)) {
      table.push(vec![
        String::from(timing.name),
        Self::format_table(timing.last),
        Self::format_table(timing.mean),
        Self::format_table(timing.worst),
      ]);
    }

    table
  }

  /// Describes the window of the means, worsts and late count, such as
  /// `Over the last 100 ticks, 2 began more than a tick (10.0 ms) late`, or that none has run yet.
  pub(crate) fn describe_window(&self) -> String {
    match (self.timings.window, self.timings.late_ticks) {
      (Some(window), Some(late)) => format!(
        "Over the last {window} ticks, {late} began more than a tick ({:.1} ms) late",
        Self::in_milliseconds(self.timings.step)
      ),
      _ => String::from("No second of ticks has run yet: means, worsts and late ticks come once one has"),
    }
  }

  /// Lists the lines of `timings tick`: the table, then the window.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = self.create_table().format_lines();

    lines.push(self.describe_window());
    lines
  }

  /// Formats `time` as milliseconds to two decimals, five characters wide so the readout keeps its width, or a dash for
  /// `None`.
  pub(crate) fn format_readout(time: Option<Duration>) -> String {
    match time {
      Some(time) => format!("{:>5.2}", Self::in_milliseconds(time)),
      None => format!("{:>5}", Self::UNREAD),
    }
  }

  /// Formats `time` as milliseconds to three decimals, so microsecond spans stay readable, or a dash for `None`.
  pub(crate) fn format_table(time: Option<Duration>) -> String {
    time.map_or_else(
      || String::from(Self::UNREAD),
      |time| format!("{:.3}", Self::in_milliseconds(time)),
    )
  }

  fn in_milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
  }
}
