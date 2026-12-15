use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::archive::game_state_check_read::GameStateCheckRead;

/// `state_check`: writes each archived part of the world as a save would and reads it back strictly, between ticks
/// (`GameStateCheckRead`). A developer's check, so a development build's.
pub(crate) struct GameStateCheckCommand;

impl CommandDeclaration for GameStateCheckCommand {
  const NAME: &'static str = "state_check";
  const ABOUT: &'static str = "copies the world as a save's snapshot would and writes each archived part as a save, \
    reading it back strictly: the copy's cost, each part's bytes and costs, and whether it came back the same";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameStateCheckCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.ask(GameStateCheckRead)
  }
}
