use xrf_game_console::{ConsoleFamily, ConsoleWraps};
use xrf_game_presentation::{GameConsoleFamily, GameConsoleState};

use crate::console::game_tools_line::GameToolsLine;

/// Tools' console family, whose lines run against `GameToolsLine<'a>`.
///
/// It wraps presentation's family, whose commands run in the line's `console`.
pub(crate) struct GameToolsFamily;

impl ConsoleFamily for GameToolsFamily {
  type Context<'a> = GameToolsLine<'a>;
}

impl ConsoleWraps<GameConsoleFamily> for GameToolsFamily {
  fn get_inner<'s, 'a: 's>(context: &'s mut GameToolsLine<'a>) -> &'s mut GameConsoleState<'a> {
    &mut context.console
  }
}
