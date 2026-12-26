use std::time::{Duration, Instant};

use xrf_game_loop::LoopTiming;
use xrf_game_overlay::OverlayBuildTimes;

use crate::play::timing::game_main_lap::GameMainLap;
use crate::play::timing::game_main_part::GameMainPart;
use crate::play::timing::game_main_window::GameMainWindow;

/// Costs of the main thread's work, always timed: iterations by part, and overlay builds by stage.
///
/// Each cost has its latest value and its mean and worst over about a second (`GameMainWindow`). The developer tools
/// format them.
#[derive(Clone, Debug, PartialEq)]
pub struct GameMainTimes {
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
  /// Work of an iteration, without the event wait.
  pub(crate) const ITERATION: &'static str = "iteration";

  /// Overlay build, from its start until the frame is passed to the view.
  pub(crate) const BUILD: &'static str = "build";

  /// Name of the iteration, then of its parts.
  pub const ITERATION_NAMES: [&'static str; 1 + GameMainPart::ALL.len()] = [
    Self::ITERATION,
    GameMainPart::ALL[0].get_name(),
    GameMainPart::ALL[1].get_name(),
    GameMainPart::ALL[2].get_name(),
    GameMainPart::ALL[3].get_name(),
    GameMainPart::ALL[4].get_name(),
  ];

  /// Name of the build, then of its parts: the game side (lines, panels, tool drawing), the egui run and tessellation.
  pub const BUILD_NAMES: [&'static str; 4] = [Self::BUILD, "game side", "egui run", "tessellation"];

  /// Creates the times from `iterations` and `builds`, whose timings must be `ITERATION_NAMES` and `BUILD_NAMES`.
  pub fn of(iterations: GameMainWindow, builds: GameMainWindow) -> Self {
    Self { iterations, builds }
  }

  /// Records the iteration timed by `lap`, ended at its last read.
  pub fn record_iteration(&mut self, lap: &GameMainLap) {
    self.iterations.record(
      lap.get_at(),
      std::iter::once(lap.get_work()).chain(lap.get_parts().iter().copied()),
    );
  }

  /// Records an overlay build from `began` to now, with the `game_side` and `layer` times.
  pub fn record_build(&mut self, began: Instant, game_side: Duration, layer: OverlayBuildTimes) {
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

  /// Returns the timing of the iteration, then of its parts.
  pub fn get_iterations(&self) -> &[LoopTiming] {
    self.iterations.get_timings()
  }

  /// Returns the main thread's wakeups per second over the last whole window, or `None` before one ended.
  pub fn get_wakeups_per_second(&self) -> Option<f64> {
    self.iterations.get_per_second()
  }

  /// Returns the timing of the build, then of its parts.
  pub fn get_builds(&self) -> &[LoopTiming] {
    self.builds.get_timings()
  }

  /// Returns the overlay builds per second over the last whole window, or `None` before one ended.
  pub fn get_builds_per_second(&self) -> Option<f64> {
    self.builds.get_per_second()
  }
}
