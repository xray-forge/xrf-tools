use xrf_game_console::{ConsoleAnswer, Pending};
use xrf_game_loop::{GameLoop, LoopStepper};

use crate::state::game_state::GameState;

/// What the console or a developer panel asks of the running game: its arguments as plain data, read against the state
/// on the loop's thread between two ticks into a typed report, which the main thread describes as the console's lines
/// or a panel shows.
///
/// The read sees the state only shared, and nothing in it changes behind a shared borrow, so a read changes nothing;
/// it holds plain data, never a sender or a hook, so it has nothing to write through either. It copies what it shows,
/// bounded, and walks no more of the registry than one of its tables: it runs inside a tick's time.
pub(crate) trait GameRead: Send + 'static {
  type Report: Send + 'static;

  /// Reads the state `stepper` holds, on the loop's thread.
  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report;

  /// The lines `report` is shown as in the console, on the main thread.
  fn describe(report: Self::Report) -> ConsoleAnswer;

  /// Asks `game_loop` for this read between two of its ticks, paused or not (`GameLoop::snapshot`), its report made
  /// the asker's answer by `map` where it is taken, and `lost` answered once the loop stopped before reading.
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
