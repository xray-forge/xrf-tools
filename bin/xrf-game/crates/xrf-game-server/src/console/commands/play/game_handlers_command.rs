use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::handlers::game_handlers_read::GameHandlersRead;

/// `handlers`: lists what scripts handle, in call order. Development runs only.
pub(crate) struct GameHandlersCommand;

impl CommandDeclaration for GameHandlersCommand {
  const NAME: &'static str = "handlers";
  const ABOUT: &'static str = "lists every script handler in the order its event calls them, with its modules and how often it ran, refused and failed";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameHandlersCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameHandlersRead)
  }
}
