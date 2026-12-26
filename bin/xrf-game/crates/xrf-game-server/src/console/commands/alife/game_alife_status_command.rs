use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::alife::game_alife_read::GameAlifeRead;

/// `alife status`: shows the state of A-Life, read between ticks. Development runs only.
pub(crate) struct GameAlifeStatusCommand;

impl CommandDeclaration for GameAlifeStatusCommand {
  const NAME: &'static str = "status";
  const GROUP: Option<&'static str> = Some(GameAlifeCommands::ALIFE);
  const ABOUT: &'static str = "shows the state of A-Life: its online objects and squads, its switch distances and its \
    last update";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameAlifeStatusCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameAlifeRead::STATUS)
  }
}
