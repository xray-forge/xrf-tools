use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::read::hooks::game_hooks_read::GameHooksRead;

/// `hooks`: every hook point the game registered and whether it was replaced, read between two ticks. A read, so a
/// development build's.
pub(crate) struct GameHooksCommand;

impl CommandDeclaration for GameHooksCommand {
  const NAME: &'static str = "hooks";
  const ABOUT: &'static str = "every hook point the game registered, in name order, with its kind (event, guard, \
    modifier, condition, effect) and whether it holds its default or was replaced";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameHooksCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.ask(GameHooksRead)
  }
}
