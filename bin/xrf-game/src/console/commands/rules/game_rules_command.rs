use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::rules::game_rules_read::GameRulesRead;

/// `rules`, the rules group's own command: lists the rules the running game plays by, a line each as its verb shows
/// it. Shipping, as a player's difficulty is theirs to read.
pub(crate) struct GameRulesCommand;

impl CommandDeclaration for GameRulesCommand {
  const NAME: &'static str = "rules";
  const ABOUT: &'static str = "lists the rules the running game plays by, which its saves keep";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameRulesCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.ask(GameRulesRead)
  }
}
