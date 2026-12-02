use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;

use crate::read::game_read::GameRead;
use crate::state::game_state::GameState;
use crate::state::game_status::GameStatus;

/// `al_time_factor` read without a value: game seconds per simulated second.
pub(crate) struct GameTimeFactorRead;

impl GameRead for GameTimeFactorRead {
  type Report = GameStatus;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStatus {
    GameStatus::read(stepper)
  }

  fn describe(status: GameStatus) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![format!("al_time_factor = {}", status.time_factor)])
  }
}
