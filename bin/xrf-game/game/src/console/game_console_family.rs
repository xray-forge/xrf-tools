use xrf_game_console::ConsoleFamily;

use crate::console::game_console_state::GameConsoleState;

/// Console context family: lines run against `GameConsoleState<'a>`, borrowing the settings store and effects for the
/// line.
pub(crate) struct GameConsoleFamily;

impl ConsoleFamily for GameConsoleFamily {
  type Context<'a> = GameConsoleState<'a>;
}
