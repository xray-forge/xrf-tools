use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::alife::game_alife_commands::GameAlifeCommands;
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `alife`, the A-Life group's own command: shows where A-Life stands, as `alife status` does, a group's name alone
/// showing its state. A read, so a development build's.
pub(crate) struct GameAlifeCommand;

impl CommandDeclaration for GameAlifeCommand {
  const NAME: &'static str = GameAlifeCommands::ALIFE;
  const ABOUT: &'static str = GameAlifeStatusCommand::ABOUT;
  const AVAILABILITY: CommandAvailability = GameAlifeStatusCommand::AVAILABILITY;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameAlifeCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: CommandNoArguments) -> ConsoleReply {
    GameAlifeStatusCommand::run(state, arguments)
  }
}
