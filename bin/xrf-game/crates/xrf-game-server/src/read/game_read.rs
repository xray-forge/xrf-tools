use xrf_game_console::{ConsoleAnswer, Pending};
use xrf_game_loop::{GameLoop, LoopStepper};
use xrf_game_state::GameState;

/// Read of the running game for the console or a developer panel. It runs on the loop thread between two ticks, and its
/// typed report becomes console lines or a panel on the main thread.
///
/// A read borrows the state immutably, so it changes nothing. It runs inside a tick, so it copies bounded data and
/// walks at most one registry table.
pub trait GameRead: Send + 'static {
  type Report: Send + 'static;

  /// Reads the state of `stepper` on the loop thread.
  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report;

  /// Returns the console lines for `report` on the main thread.
  fn describe(report: Self::Report) -> ConsoleAnswer;

  /// Requests this read from `game_loop` between two ticks, paused or not. `map` turns the report into the answer, and
  /// `lost` is the answer when the loop stops first.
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
