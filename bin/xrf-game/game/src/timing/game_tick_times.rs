use std::time::Duration;

use xrf_game_developer::{DeveloperTable, DeveloperTableColumn};
use xrf_game_loop::{GameLoop, LoopTiming, LoopTimings};

use crate::state::game_state::GameState;

/// What the loop's ticks cost, read once from what the loop publishes beside its pace (`LoopFeed::get_timings`), never
/// from the state: the whole tick, the step, each system in it and the frame's assembly, the latest and the mean and
/// worst over the last second, with how late ticks began. The frame readout's line, the graphics panel's table,
/// `tick_times`' lines and the status reading's `loop` are all made here, so they show the same figures in one wording.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GameTickTimes {
  timings: LoopTimings,
}

impl GameTickTimes {
  /// What a figure not known yet shows in place of its number.
  pub(crate) const UNREAD: &'static str = "-";

  /// The loop's tick times as `game_loop` last published them.
  pub(crate) fn read(game_loop: &GameLoop<GameState>) -> Self {
    Self::of(game_loop.get_feed().get_timings())
  }

  /// The tick times `timings` hold.
  pub(crate) fn of(timings: LoopTimings) -> Self {
    Self { timings }
  }

  /// The figures as the loop published them, which the status reading writes.
  #[cfg(any(feature = "mcp", test))]
  pub(crate) fn get_timings(&self) -> &LoopTimings {
    &self.timings
  }

  /// The frame readout's line: the whole tick's mean and worst over the last second and the worst lateness, then how
  /// many ticks began a tick late where any did, as `Loop 0.42 ms · worst 1.30 ms · late 0.90 ms`; a dash for each
  /// figure before the first second of ticks ran.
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

  /// The graphics panel's table, and `tick_times`' first lines: each span's latest, mean and worst milliseconds, then
  /// the lateness's, a dash where a figure is not known yet.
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

  /// What the means, worsts and late count cover and how many ticks began late, as
  /// `Over the last 100 ticks, 2 began more than a tick (10.0 ms) late`; before the first second of ticks ran, that
  /// none has.
  pub(crate) fn describe_window(&self) -> String {
    match (self.timings.window, self.timings.late_ticks) {
      (Some(window), Some(late)) => format!(
        "Over the last {window} ticks, {late} began more than a tick ({:.1} ms) late",
        Self::in_milliseconds(self.timings.step)
      ),
      _ => String::from("No second of ticks has run yet: means, worsts and late ticks come once one has"),
    }
  }

  /// `tick_times`' answer: the table's lines, then what its window covers.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = self.create_table().format_lines();

    lines.push(self.describe_window());
    lines
  }

  /// `time` in milliseconds to two decimals in a field five wide, as the readout keeps its width; a dash for none. The
  /// main thread's line words its times so too (`GameMainTimes`).
  pub(crate) fn format_readout(time: Option<Duration>) -> String {
    match time {
      Some(time) => format!("{:>5.2}", Self::in_milliseconds(time)),
      None => format!("{:>5}", Self::UNREAD),
    }
  }

  /// `time` in milliseconds to three decimals, as a span of a few microseconds still reads; a dash for none. The main
  /// thread's table words its times so too (`GameMainTimes`).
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
