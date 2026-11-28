use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;

use crate::console::read::game_console_read::GameConsoleRead;
use crate::state::game_state::GameState;
use crate::state::game_status::GameStatus;

/// `game_time`'s read with no time: the time of day the game stands at, and the factor it runs at.
pub(crate) struct GameTimeOfDayRead;

impl GameConsoleRead for GameTimeOfDayRead {
  type Report = GameStatus;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStatus {
    GameStatus::read(stepper)
  }

  fn describe(status: GameStatus) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![format!(
      "Game time {}, at {} game seconds a second",
      status.format_time_of_day(),
      status.time_factor
    )])
  }
}
