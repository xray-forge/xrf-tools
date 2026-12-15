use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};
use xrf_game_state::{GameCommand, GameWorldCommand};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `noclip`: switches the player between walking and flying through everything, as its key does, through the loop,
/// recorded and refused during replays.
pub(crate) struct GameNoclipCommand;

impl CommandDeclaration for GameNoclipCommand {
  const NAME: &'static str = "noclip";
  const ABOUT: &'static str = "switches between walking and flying through everything";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameNoclipCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.send(GameCommand::World(GameWorldCommand::Noclip), "Movement switched")
  }
}
