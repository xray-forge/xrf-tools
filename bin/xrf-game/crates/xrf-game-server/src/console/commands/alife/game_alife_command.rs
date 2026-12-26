use xrf_game_command::{CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;

/// `alife`: shows the state of A-Life, as `alife status` does. Development runs only.
pub(crate) struct GameAlifeCommand;

impl CommandDeclaration for GameAlifeCommand {
  const NAME: &'static str = GameAlifeCommands::ALIFE;
  const ABOUT: &'static str = GameAlifeStatusCommand::ABOUT;

  type Availability = <GameAlifeStatusCommand as CommandDeclaration>::Availability;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameAlifeCommand {
  fn run(line: &mut GameServerLine<'_>, arguments: CommandNoArguments) -> ConsoleReply {
    GameAlifeStatusCommand::run(line, arguments)
  }
}
