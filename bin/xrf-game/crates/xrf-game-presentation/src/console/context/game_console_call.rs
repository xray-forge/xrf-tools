use crate::console::context::game_console_game::GameConsoleGame;
use crate::console::context::game_console_play::GameConsolePlay;
use crate::console::game_console::GameConsole;

/// Console with all that is lent to it for one line.
pub(crate) struct GameConsoleCall<'a> {
  pub(crate) console: &'a mut GameConsole,
  pub(crate) play: GameConsolePlay<'a>,
  /// Running game; `None` until it opens.
  pub(crate) game: Option<GameConsoleGame<'a>>,
}
