use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::alife::game_alife_read::GameAlifeRead;

/// `alife status`, a verb of the A-Life group: shows where A-Life stands, read between ticks. A read, so a development
/// build's.
pub(crate) struct GameAlifeStatusCommand;

impl CommandDeclaration for GameAlifeStatusCommand {
  const NAME: &'static str = "status";
  const GROUP: Option<&'static str> = Some(GameAlifeCommands::ALIFE);
  const ABOUT: &'static str = "where A-Life stands: its objects online and in squads, its distances, its last update";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameAlifeStatusCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameAlifeRead::STATUS)
  }
}
