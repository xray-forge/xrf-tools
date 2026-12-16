use xrf_game_console::{ConsoleFamily, ConsoleWraps};
use xrf_game_server::{GameServerFamily, GameServerLine};

use crate::console::game_console_state::GameConsoleState;

/// Console context family: lines run against `GameConsoleState<'a>`, borrowing the settings store and effects for the
/// line. It wraps the server's family, whose commands run in the state's server line.
pub struct GameConsoleFamily;

impl ConsoleFamily for GameConsoleFamily {
  type Context<'a> = GameConsoleState<'a>;
}

impl ConsoleWraps<GameServerFamily> for GameConsoleFamily {
  fn get_inner<'s, 'a: 's>(context: &'s mut GameConsoleState<'a>) -> &'s mut GameServerLine<'a> {
    &mut context.server
  }
}
