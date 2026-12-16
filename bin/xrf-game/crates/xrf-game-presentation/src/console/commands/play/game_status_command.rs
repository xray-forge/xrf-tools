use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_server::GameStatusRead;

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `status`: where the game stands, read between two ticks. A read, so a development run's.
pub(crate) struct GameStatusCommand;

impl CommandDeclaration for GameStatusCommand {
  const NAME: &'static str = "status";
  const ABOUT: &'static str = "where the game stands: its tick and day, the camera, the objects";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameStatusCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.server.ask(GameStatusRead)
  }
}
