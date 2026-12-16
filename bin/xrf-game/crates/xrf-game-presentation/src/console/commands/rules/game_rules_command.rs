use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::rules::game_rules_read::GameRulesRead;

/// `rules`, the rules group's own command: lists the rules the running game plays by, a line each as its verb shows
/// it. Release, as a player's difficulty is theirs to read.
pub(crate) struct GameRulesCommand;

impl CommandDeclaration for GameRulesCommand {
  const NAME: &'static str = "rules";
  const ABOUT: &'static str = "lists the rules the running game plays by, which its saves keep";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameRulesCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.server.ask(GameRulesRead)
  }
}
