use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;

use crate::state::game_state::GameState;

/// What a console command asks of the running game: its arguments as plain data, read against the state on the loop's
/// thread between two ticks into a typed report, which the main thread describes as the console's lines.
///
/// The read sees the state only shared, and nothing in it changes behind a shared borrow, so a read changes nothing;
/// it holds plain data, never a sender or a hook, so it has nothing to write through either. It copies what it shows,
/// bounded, and never walks the whole registry: it runs inside a tick's time.
pub(crate) trait GameConsoleRead: Send + 'static {
  type Report: Send + 'static;

  /// Reads the state `stepper` holds, on the loop's thread.
  fn read(self, stepper: &LoopStepper<GameState>) -> Self::Report;

  /// The lines `report` is shown as, on the main thread.
  fn describe(report: Self::Report) -> ConsoleAnswer;
}
