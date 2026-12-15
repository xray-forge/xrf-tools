use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::{CommandAvailability, CommandDeclaration, CommandNoArguments};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::game_status_read::GameStatusRead;

/// `status`: where the game stands, read between two ticks. A read, so a development build's.
pub(crate) struct GameStatusCommand;

impl CommandDeclaration for GameStatusCommand {
  const NAME: &'static str = "status";
  const ABOUT: &'static str = "where the game stands: its tick and day, the camera, the objects";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameStatusCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.ask(GameStatusRead)
  }
}
