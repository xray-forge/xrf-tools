use xrf_game_console::{ConsoleAnswer, Pending};
use xrf_game_loop::{GameLoop, LoopStepper};

use crate::state::game_state::GameState;

/// Read of the running game asked by the console or a developer panel. It runs on the loop thread between two ticks and
/// returns a typed report that the main thread turns into console lines or a panel.
///
/// A read sees the state only through a shared borrow and holds plain data, never a sender or hook, so it changes
/// nothing. It copies bounded data and walks at most one registry table, since it runs inside a tick.
pub(crate) trait GameRead: Send + 'static {
  type Report: Send + 'static;

  /// Reads the state `stepper` holds on the loop thread.
  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report;

  /// Returns the console lines for `report` on the main thread.
  fn describe(report: Self::Report) -> ConsoleAnswer;

  /// Asks `game_loop` for this read between two ticks, paused or not (`GameLoop::snapshot`). `map` turns the report
  /// into the answer, and `lost` is answered when the loop stops before reading.
  fn ask<T: 'static>(
    self,
    game_loop: &GameLoop<GameState>,
    map: impl FnOnce(Self::Report) -> T + 'static,
    lost: &str,
  ) -> Pending<T>
  where
    Self: Sized,
  {
    Pending::new(
      game_loop.snapshot(move |stepper: &LoopStepper<GameState>| self.read(stepper)),
      map,
      lost,
    )
  }
}
