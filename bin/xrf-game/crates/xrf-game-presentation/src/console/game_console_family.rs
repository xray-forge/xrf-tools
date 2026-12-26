use xrf_game_console::{ConsoleFamily, ConsoleWraps};
use xrf_game_server::{GameServerFamily, GameServerLine};

use crate::console::game_console_state::GameConsoleState;

/// Console context family whose lines run against `GameConsoleState<'a>`. It wraps the server's family.
pub struct GameConsoleFamily;

impl ConsoleFamily for GameConsoleFamily {
  type Context<'a> = GameConsoleState<'a>;
}

impl ConsoleWraps<GameServerFamily> for GameConsoleFamily {
  fn get_inner<'s, 'a: 's>(context: &'s mut GameConsoleState<'a>) -> &'s mut GameServerLine<'a> {
    &mut context.server
  }
}
