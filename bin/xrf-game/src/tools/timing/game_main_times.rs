use std::time::{Duration, Instant};

use xrf_game_devtools::{DevtoolsTable, DevtoolsTableColumn};
use xrf_game_loop::LoopTiming;
use xrf_game_overlay::OverlayBuildTimes;

use crate::tools::timing::game_main_lap::GameMainLap;
use crate::tools::timing::game_main_part::GameMainPart;
use crate::tools::timing::game_main_window::GameMainWindow;
use crate::tools::timing::game_tick_times::GameTickTimes;

/// Main thread work costs, always timed and kept on the main thread only: iteration work without the event wait and its
/// parts, wakeups per second, and overlay builds split into game side, egui run and tessellation with builds
/// per second. Each keeps the latest and the mean and worst over about a second (`GameMainWindow`), and every main
/// times view (readout, graphics panel, `timings main`, status `main`) is formatted here like `GameTickTimes`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameMainTimes {
  iterations: GameMainWindow,
  builds: GameMainWindow,
}

impl Default for GameMainTimes {
  fn default() -> Self {
    Self::of(
      GameMainWindow::new(&Self::ITERATION_NAMES),
      GameMainWindow::new(&Self::BUILD_NAMES),
    )
  }
}

impl GameMainTimes {
  /// Iteration work from start to end, excluding the event wait.
  pub(crate) const ITERATION: &'static str = "iteration";

  /// Overlay build, from start to handing the frame to the view.
  pub(crate) const BUILD: &'static str = "build";

  /// Iteration name, then part names.
  pub(crate) const ITERATION_NAMES: [&'static str; 1 + GameMainPart::ALL.len()] = [
    Self::ITERATION,
    GameMainPart::ALL[0].get_name(),
    GameMainPart::ALL[1].get_name(),
    GameMainPart::ALL[2].get_name(),
    GameMainPart::ALL[3].get_name(),
    GameMainPart::ALL[4].get_name(),
  ];

  /// Build name, then game side (lines, panels, tool drawing), egui run and tessellation.
  pub(crate) const BUILD_NAMES: [&'static str; 4] = [Self::BUILD, "game side", "egui run", "tessellation"];

  /// Creates the times from `iterations` and `builds`, named `ITERATION_NAMES` and `BUILD_NAMES`.
  pub(crate) fn of(iterations: GameMainWindow, builds: GameMainWindow) -> Self {
    Self { iterations, builds }
  }

  /// Records an iteration as `lap` timed it, ended at its last read.
  pub(crate) fn record_iteration(&mut self, lap: &GameMainLap) {
    self.iterations.record(
      lap.get_at(),
      std::iter::once(lap.get_work()).chain(lap.get_parts().iter().copied()),
    );
  }

  /// Records an overlay build begun at `began` and ending now, with `game_side` and `layer` build times.
  pub(crate) fn record_build(&mut self, began: Instant, game_side: Duration, layer: OverlayBuildTimes) {
    let now: Instant = Instant::now();

    self.builds.record(
      now,
      [
        now.saturating_duration_since(began),
        game_side,
        layer.run,
        layer.tessellation,
      ],
    );
  }

  /// Returns the iteration timing, then part timings.
  pub(crate) fn get_iterations(&self) -> &[LoopTiming] {
    self.iterations.get_timings()
  }

  /// Returns main thread wakeups per second over the last whole window; `None` before one ended.
  pub(crate) fn get_wakeups_per_second(&self) -> Option<f64> {
    self.iterations.get_per_second()
  }

  /// Returns the build timing, then part timings.
  pub(crate) fn get_builds(&self) -> &[LoopTiming] {
    self.builds.get_timings()
  }

  /// Returns overlay builds per second over the last whole window; `None` before one ended.
  pub(crate) fn get_builds_per_second(&self) -> Option<f64> {
    self.builds.get_per_second()
  }

  /// Creates the frame readout line: iteration mean and worst over the last second, build mean and wakeups per second,
  /// such as `Main  0.42 ms · worst  1.30 ms · build  0.90 ms ·  128 wakeups/s`. Each field is a dash before the first
  /// second.
  pub(crate) fn create_readout_line(&self) -> String {
    let iteration: Option<&LoopTiming> = self.get_iterations().first();
    let build: Option<&LoopTiming> = self.get_builds().first();

    format!(
      "Main {} ms · worst {} ms · build {} ms · {} wakeups/s",
      GameTickTimes::format_readout(iteration.and_then(|timing| timing.mean)),
      GameTickTimes::format_readout(iteration.and_then(|timing| timing.worst)),
      GameTickTimes::format_readout(build.and_then(|timing| timing.mean)),
      Self::format_rate(self.get_wakeups_per_second(), 4),
    )
  }

  /// Creates the graphics panel table and first `timings main` lines: iteration and parts, then build and parts, with
  /// latest, mean and worst milliseconds or a dash when unknown. The iteration row adds wakeups per second and the
  /// build row builds per second.
  pub(crate) fn create_table(&self) -> DevtoolsTable {
    let mut table: DevtoolsTable = DevtoolsTable::new(vec![
      DevtoolsTableColumn::text("part"),
      DevtoolsTableColumn::number("last ms"),
      DevtoolsTableColumn::number("mean ms"),
      DevtoolsTableColumn::number("worst ms"),
      DevtoolsTableColumn::number("per s"),
    ]);

    for (timings, per_second) in [
      (self.get_iterations(), self.get_wakeups_per_second()),
      (self.get_builds(), self.get_builds_per_second()),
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

  /// Describes the window means, worsts and rates cover: the last second, excluding the event wait, or that none ran
  /// yet.
  pub(crate) fn describe_window(&self) -> String {
    if self.get_wakeups_per_second().is_some() || self.get_builds_per_second().is_some() {
      String::from("Over the last second; an iteration's time leaves out its wait for events")
    } else {
      String::from("No second has run yet: means, worsts and rates come once one has")
    }
  }

  /// Returns the `timings main` answer: table lines, then the window description.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = self.create_table().format_lines();

    lines.push(self.describe_window());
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
