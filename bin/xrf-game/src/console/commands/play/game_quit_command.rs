use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `quit`: asks play to quit the game. Shipping, as the menu's Quit runs it.
pub(crate) struct GameQuitCommand;

impl CommandDeclaration for GameQuitCommand {
  const NAME: &'static str = "quit";
  const ABOUT: &'static str = "quits the game";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameQuitCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.effects.push(GameConsoleEffect::Quit);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Quitting")]))
  }
}
