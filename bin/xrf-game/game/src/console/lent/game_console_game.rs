use xrf_game_loop::GameLoop;

use crate::console::lent::game_console_weather::GameConsoleWeather;
use crate::state::game_state::GameState;

/// What a console line is lent of the running game for that line: its loop, read between ticks and sent commands, and
/// its weather, presentation's, with the view it plays in.
pub(crate) struct GameConsoleGame<'a> {
  pub game_loop: &'a GameLoop<GameState>,
  pub weather: GameConsoleWeather<'a>,
}
