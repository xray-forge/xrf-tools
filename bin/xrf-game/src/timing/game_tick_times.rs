use std::time::Duration;

use xrf_game_developer::{DeveloperTable, DeveloperTableColumn};
use xrf_game_loop::{GameLoop, LoopTiming, LoopTimings};

use crate::state::game_state::GameState;

/// Loop tick costs read once from what the loop publishes beside its pace (`LoopSnapshots::get_timings`), never from
/// the state: whole tick, step, each system and frame assembly, with latest, mean and worst over the last second and
/// lateness. The readout, graphics panel, `tick_times` and status `loop` are formatted here, so they agree.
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

  /// Returns the published figures the status reading writes.
  pub(crate) fn get_timings(&self) -> &LoopTimings {
    &self.timings
  }

  /// Creates the frame readout line: tick mean and worst over the last second, worst lateness, and the late tick count
  /// when any, such as `Loop 0.42 ms · worst 1.30 ms · late 0.90 ms`. Each figure is a dash before the first second of
  /// ticks.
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

  /// Creates the graphics panel table and first `tick_times` lines: latest, mean and worst milliseconds per span, then
  /// lateness, with a dash when unknown.
  pub(crate) fn create_table(&self) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::text("span"),
      DeveloperTableColumn::number("last ms"),
      DeveloperTableColumn::number("mean ms"),
      DeveloperTableColumn::number("worst ms"),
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

  /// Describes the window the means, worsts and late count cover, such as `Over the last 100 ticks, 2 began more than a
  /// tick (10.0 ms) late`, or that none ran yet.
  pub(crate) fn describe_window(&self) -> String {
    match (self.timings.window, self.timings.late_ticks) {
      (Some(window), Some(late)) => format!(
        "Over the last {window} ticks, {late} began more than a tick ({:.1} ms) late",
        Self::in_milliseconds(self.timings.step)
      ),
      _ => String::from("No second of ticks has run yet: means, worsts and late ticks come once one has"),
    }
  }

  /// Returns the `tick_times` answer: table lines, then the window description.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = self.create_table().format_lines();

    lines.push(self.describe_window());
    lines
  }

  /// Formats `time` as milliseconds to two decimals in a five-wide field, keeping the readout width; a dash for `None`.
  /// `GameMainTimes` formats its line the same way.
  pub(crate) fn format_readout(time: Option<Duration>) -> String {
    match time {
      Some(time) => format!("{:>5.2}", Self::in_milliseconds(time)),
      None => format!("{:>5}", Self::UNREAD),
    }
  }

  /// Formats `time` as milliseconds to three decimals, so microsecond spans still read; a dash for `None`.
  /// `GameMainTimes` formats its table the same way.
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
