use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::game_status_read::GameStatusRead;

/// `status`: shows the running game's tick, time, camera and objects. Development runs only.
pub(crate) struct GameStatusCommand;

impl CommandDeclaration for GameStatusCommand {
  const NAME: &'static str = "status";
  const ABOUT: &'static str = "shows the state of the game: its tick and day, its camera and its objects";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameStatusCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameStatusRead)
  }
}
