use xrf_game_command::{CommandDeclaration, CommandNoArguments, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::game_server_family::GameServerFamily;
use crate::console::game_server_line::GameServerLine;
use crate::read::hooks::game_hooks_read::GameHooksRead;

/// `hooks`: every hook point the game registered and whether it was replaced, read between two ticks. A read, so a
/// development run's.
pub(crate) struct GameHooksCommand;

impl CommandDeclaration for GameHooksCommand {
  const NAME: &'static str = "hooks";
  const ABOUT: &'static str = "every hook point the game registered, in name order, with its kind (event, guard, \
    modifier, condition, effect) and whether it holds its default or was replaced";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameServerFamily> for GameHooksCommand {
  fn run(line: &mut GameServerLine<'_>, _: CommandNoArguments) -> ConsoleReply {
    line.ask(GameHooksRead)
  }
}
