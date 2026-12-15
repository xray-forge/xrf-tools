use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::alife::game_alife_read::GameAlifeRead;

/// `alife status`, a verb of the A-Life group: shows where A-Life stands, read between ticks. A read, so a development
/// build's.
pub(crate) struct GameAlifeStatusCommand;

impl CommandDeclaration for GameAlifeStatusCommand {
  const NAME: &'static str = "status";
  const GROUP: Option<&'static str> = Some(GameAlifeCommands::ALIFE);
  const ABOUT: &'static str = "where A-Life stands: its objects online and in squads, its distances, its last update";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameAlifeStatusCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.ask(GameAlifeRead::STATUS)
  }
}
