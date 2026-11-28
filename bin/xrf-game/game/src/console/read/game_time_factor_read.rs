use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;

use crate::console::read::game_console_read::GameConsoleRead;
use crate::state::game_state::GameState;
use crate::state::game_status::GameStatus;

/// `al_time_factor`'s read with no value: the game seconds a simulated second the day runs at.
pub(crate) struct GameTimeFactorRead;

impl GameConsoleRead for GameTimeFactorRead {
  type Report = GameStatus;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStatus {
    GameStatus::read(stepper)
  }

  fn describe(status: GameStatus) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![format!("al_time_factor = {}", status.time_factor)])
  }
}
