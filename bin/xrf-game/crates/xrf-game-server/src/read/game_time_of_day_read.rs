use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_state::{GameState, GameStatus};

use crate::read::game_read::GameRead;

/// Read of `time` without a time: the time of day and the time factor.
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
