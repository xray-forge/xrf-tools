use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_state::{GameRules, GameState};

use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::read::game_read::GameRead;

/// Read of `rules`, and of `rules difficulty` alone: every rule of the running game, one per line.
pub(crate) struct GameRulesRead;

impl GameRulesRead {
  /// Answer for a game whose definitions declare no difficulty.
  pub(crate) const NO_DIFFICULTY: &'static str =
    "No definition declares a difficulty, so the game has no rules to change";
}

impl GameRead for GameRulesRead {
  type Report = GameRules;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameRules {
    stepper.get_state().rules.clone()
  }

  fn describe(rules: GameRules) -> ConsoleAnswer {
    let GameRules { difficulties } = rules;

    if difficulties.is_empty() {
      return ConsoleAnswer::succeed(vec![String::from(Self::NO_DIFFICULTY)]);
    }

    ConsoleAnswer::succeed(
      difficulties
        .iter()
        .map(|(difficulty, choice)| GameRulesDifficultyCommand::describe_choice(difficulty, choice))
        .collect(),
    )
  }
}
