use xrf_game_command::{CommandAvailability, CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};

use crate::console::game_console_effect::GameConsoleEffect;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// `stop`, `start`'s pair and X-Ray's `disconnect`: asks play to stop the game running or loading, back to no game.
/// Shipping, as the menu's Stop game runs it.
pub(crate) struct GameStopCommand;

impl CommandDeclaration for GameStopCommand {
  const NAME: &'static str = "stop";
  const ABOUT: &'static str = "stops the game running or loading, freeing it and its level, back to no game";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameStopCommand {
  fn run(state: &mut GameConsoleState<'_>, _: CommandNoArguments) -> ConsoleReply {
    state.effects.push(GameConsoleEffect::Stop);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("Stopping the game")]))
  }
}
