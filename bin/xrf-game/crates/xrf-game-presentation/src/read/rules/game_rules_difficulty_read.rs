use xrf_game_console::ConsoleAnswer;
use xrf_game_contract::Difficulty;
use xrf_game_loop::LoopStepper;
use xrf_game_state::GameState;

use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::read::game_read::GameRead;

/// `rules difficulty` read without a value: the difficulty the running game plays at.
pub(crate) struct GameRulesDifficultyRead;

impl GameRead for GameRulesDifficultyRead {
  type Report = Difficulty;

  fn read(self, stepper: &LoopStepper<GameState>) -> Difficulty {
    stepper.get_state().rules.difficulty
  }

  fn describe(difficulty: Difficulty) -> ConsoleAnswer {
    ConsoleAnswer::succeed(vec![GameRulesDifficultyCommand::describe_value(difficulty)])
  }
}
