use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::rules::game_rules_command::GameRulesCommand;
use crate::console::commands::rules::game_rules_difficulty_command::GameRulesDifficultyCommand;
use crate::console::game_server_family::GameServerFamily;

/// Console commands for the running game's rules. Changes go through the loop, so they are recorded, and refused during
/// replays. The game's saves keep them.
pub(crate) struct GameRulesCommands;

impl GameRulesCommands {
  /// Registers rules commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameServerFamily>) {
    registry.register(ConsoleCommand::of::<GameRulesCommand>());
    registry.register(ConsoleCommand::of::<GameRulesDifficultyCommand>());
  }
}
