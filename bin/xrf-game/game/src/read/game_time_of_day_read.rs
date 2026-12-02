use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;

use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;
use crate::state::game_status::GameStatus;

/// `game_time` read without a time: the current time of day and time factor.
pub(crate) struct GameTimeOfDayRead;

impl GameRead for GameTimeOfDayRead {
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
