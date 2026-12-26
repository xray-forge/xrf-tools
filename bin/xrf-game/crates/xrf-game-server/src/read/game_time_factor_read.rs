use xrf_game_command::CommandDeclaration;
use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_state::{GameState, GameStatus};

use crate::console::commands::time::game_time_factor_command::GameTimeFactorCommand;
use crate::read::game_read::GameRead;

/// Read of `time factor` without a value: the game seconds per simulated second.
pub(crate) struct GameTimeFactorRead;

impl GameRead for GameTimeFactorRead {
  type Report = GameStatus;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStatus {
    GameStatus::read(stepper)
  }

  fn describe(status: GameStatus) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![format!(
      "{} = {}",
      GameTimeFactorCommand::signature().format_name(),
      status.time_factor
    )])
  }
}
