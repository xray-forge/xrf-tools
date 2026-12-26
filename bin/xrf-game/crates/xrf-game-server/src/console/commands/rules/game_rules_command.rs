use xrf_game_command::{CommandDeclaration, CommandNoArguments, Release};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::rules::game_rules_read::GameRulesRead;

/// `rules`: lists the rules of the running game, one per line. Available in release runs.
pub(crate) struct GameRulesCommand;

impl CommandDeclaration for GameRulesCommand {
  const NAME: &'static str = "rules";
  const ABOUT: &'static str = "lists the rules the running game plays by, which its saves keep";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameRulesCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameRulesRead)
  }
}
