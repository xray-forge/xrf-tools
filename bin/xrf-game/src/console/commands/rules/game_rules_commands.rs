use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::rules::game_rules_command::GameRulesCommand;
use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for the rules the running game plays by. Changes go through the loop, so they are recorded,
/// replayed, refused during replays and kept by the game's saves; reads happen between ticks.
pub(crate) struct GameRulesCommands;

impl GameRulesCommands {
  /// Registers rules commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameRulesCommand>());
    registry.register(ConsoleCommand::of::<GameRulesDifficultyCommand>());
  }
}
