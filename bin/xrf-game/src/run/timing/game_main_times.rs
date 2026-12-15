use std::time::{Duration, Instant};

use xrf_game_loop::LoopTiming;
use xrf_game_overlay::OverlayBuildTimes;

use crate::run::timing::game_main_lap::GameMainLap;
use crate::run::timing::game_main_part::GameMainPart;
use crate::run::timing::game_main_window::GameMainWindow;

/// Main thread work costs, always timed and kept on the main thread only: iteration work without the event wait and its
/// parts, wakeups per second, and overlay builds split into game side, egui run and tessellation with builds
/// per second. Each keeps the latest and the mean and worst over about a second (`GameMainWindow`). It is data alone,
/// as the loop's `LoopTimings` are: the developer tools format every view of it (readout, graphics panel,
/// `timings main`, status `main`).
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
}
