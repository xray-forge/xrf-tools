use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_state::{GameRules, GameState};

use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::read::game_read::GameRead;

/// `rules` read: every rule the running game plays by, a line each as its own verb shows it.
pub(crate) struct GameRulesRead;

impl GameRead for GameRulesRead {
  type Report = GameRules;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameRules {
    stepper.get_state().rules
  }

  fn describe(rules: GameRules) -> ConsoleAnswer {
    let GameRules { difficulty } = rules;

    ConsoleAnswer::succeed(vec![GameRulesDifficultyCommand::describe_value(difficulty)])
  }
}
