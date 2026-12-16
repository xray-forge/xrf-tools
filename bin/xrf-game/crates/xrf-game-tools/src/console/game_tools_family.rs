use xrf_game_console::{ConsoleFamily, ConsoleWraps};
use xrf_game_presentation::{GameConsoleFamily, GameConsoleState};

use crate::console::game_tools_line::GameToolsLine;

/// The tools' console family: lines run against `GameToolsLine<'a>`, presentation's line with the tools' own state
/// beside it. It wraps presentation's family, whose commands, the server's among them, run in the line's
/// `console`.
pub(crate) struct GameToolsFamily;

impl ConsoleFamily for GameToolsFamily {
  type Context<'a> = GameToolsLine<'a>;
}

impl ConsoleWraps<GameConsoleFamily> for GameToolsFamily {
  fn get_inner<'s, 'a: 's>(context: &'s mut GameToolsLine<'a>) -> &'s mut GameConsoleState<'a> {
    &mut context.console
  }
}
