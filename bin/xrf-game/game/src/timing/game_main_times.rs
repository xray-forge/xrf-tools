use std::time::{Duration, Instant};

use xrf_game_developer::{DeveloperBuildTimes, DeveloperTable, DeveloperTableColumn};
use xrf_game_loop::LoopTiming;

use crate::timing::game_main_lap::GameMainLap;
use crate::timing::game_main_part::GameMainPart;
use crate::timing::game_main_window::GameMainWindow;
use crate::timing::game_tick_times::GameTickTimes;

/// What the main thread's work costs, always timed and kept on the main thread alone, never sent to the loop: each
/// iteration's work with the wait for the platform's events left out, and its parts as the profiler scopes bound them;
/// how often it woke a second; and each build of the developer layer, split into the game's side (the readout's lines,
/// the panels filled, what the tools draw), egui's run and the tessellation into the layer, with how often it was built
/// a second. Each kept as the loop keeps its ticks' (`GameMainWindow`): the latest, and the mean and worst over about a
/// second. The frame readout's line, the graphics panel's table, `main_times`' lines and the status reading's `main`
/// are all made here, worded as the loop's tick times are (`GameTickTimes`).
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
  /// An iteration's work from its start to its end, the wait for the platform's events left out.
  pub(crate) const ITERATION: &'static str = "iteration";

  /// A build of the developer layer, from its start to the layer handed to the view.
  pub(crate) const BUILD: &'static str = "build";

  /// The iteration, then each of its parts.
  pub(crate) const ITERATION_NAMES: [&'static str; 1 + GameMainPart::ALL.len()] = [
    Self::ITERATION,
    GameMainPart::ALL[0].get_name(),
    GameMainPart::ALL[1].get_name(),
    GameMainPart::ALL[2].get_name(),
    GameMainPart::ALL[3].get_name(),
    GameMainPart::ALL[4].get_name(),
  ];

  /// The build, then the game's side of it (its lines, the panels filled, the tools' drawing), egui's run, and the
  /// tessellation into the layer.
  pub(crate) const BUILD_NAMES: [&'static str; 4] = [Self::BUILD, "game side", "egui run", "tessellation"];

  /// The times `iterations` and `builds` keep, named `ITERATION_NAMES` and `BUILD_NAMES`.
  pub(crate) fn of(iterations: GameMainWindow, builds: GameMainWindow) -> Self {
    Self { iterations, builds }
  }

  /// Takes an iteration as `lap` timed it, ended at its last read.
  pub(crate) fn record_iteration(&mut self, lap: &GameMainLap) {
    self.iterations.record(
      lap.get_at(),
      std::iter::once(lap.get_work()).chain(lap.get_parts().iter().copied()),
    );
  }

  /// Takes a build of the developer layer begun at `began`, ending now: the game's side took `game_side` and the
  /// layer's own build `layer`.
  pub(crate) fn record_build(&mut self, began: Instant, game_side: Duration, layer: DeveloperBuildTimes) {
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

  /// The iteration's and its parts' timings, in that order.
  pub(crate) fn get_iterations(&self) -> &[LoopTiming] {
    self.iterations.get_timings()
  }

  /// How many times the main thread woke a second over the last whole window, none before one ended.
  pub(crate) fn get_wakeups_per_second(&self) -> Option<f64> {
    self.iterations.get_per_second()
  }

  /// The build's and its parts' timings, in that order.
  pub(crate) fn get_builds(&self) -> &[LoopTiming] {
    self.builds.get_timings()
  }

  /// How many times the developer layer was built a second over the last whole window, none before one ended.
  pub(crate) fn get_builds_per_second(&self) -> Option<f64> {
    self.builds.get_per_second()
  }

  /// The frame readout's line: the iteration's mean and worst over the last second, the build's mean, and how many
  /// times the main thread woke a second, as `Main  0.42 ms · worst  1.30 ms · build  0.90 ms ·  128 wakeups/s`; a
  /// dash in each field before the first second ran.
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

  /// The graphics panel's table, and `main_times`' first lines: the iteration and each of its parts, then the build
  /// and each of its, their latest, mean and worst milliseconds, a dash where a figure is not known yet; the
  /// iteration's row with how many times the main thread woke a second, the build's with how many builds a second.
  pub(crate) fn create_table(&self) -> DeveloperTable {
    let mut table: DeveloperTable = DeveloperTable::new(vec![
      DeveloperTableColumn::text("part"),
      DeveloperTableColumn::number("last ms"),
      DeveloperTableColumn::number("mean ms"),
      DeveloperTableColumn::number("worst ms"),
      DeveloperTableColumn::number("per s"),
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

  /// What the means, worsts and rates cover: the last second, the wait for events left out of an iteration; before the
  /// first second ran, that none has.
  pub(crate) fn describe_window(&self) -> String {
    if self.get_wakeups_per_second().is_some() || self.get_builds_per_second().is_some() {
      String::from("Over the last second; an iteration's time leaves out its wait for events")
    } else {
      String::from("No second has run yet: means, worsts and rates come once one has")
    }
  }

  /// `main_times`' answer: the table's lines, then what its window covers.
  pub(crate) fn describe(&self) -> Vec<String> {
    let mut lines: Vec<String> = self.create_table().format_lines();

    lines.push(self.describe_window());
    lines
  }

  /// `rate` a second as a whole number, right-aligned in a field `width` wide; a dash for none.
  fn format_rate(rate: Option<f64>, width: usize) -> String {
    match rate {
      Some(rate) => format!("{rate:>width$.0}"),
      None => format!("{:>width$}", GameTickTimes::UNREAD),
    }
  }
}
