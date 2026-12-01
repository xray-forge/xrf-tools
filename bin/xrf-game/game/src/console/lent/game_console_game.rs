use std::sync::{Arc, Mutex};

use xrf_game_loop::GameLoop;

use crate::console::lent::game_console_music::GameConsoleMusic;
use crate::console::lent::game_console_weather::GameConsoleWeather;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_frame_times::GameFrameTimes;
use crate::state::game_state::GameState;
use crate::view::game_viewpoint::GameViewpoint;

/// What a console line is lent of the running game for that line: its loop, read between ticks and sent commands, its
/// weather and its level's music, presentation's, with the view they play in, the view's recent frame times, what the
/// view follows, and what A-Life told.
pub(crate) struct GameConsoleGame<'a> {
  pub game_loop: &'a GameLoop<GameState>,
  pub alife_history: &'a GameAlifeHistory,
  pub weather: GameConsoleWeather<'a>,
  pub music: GameConsoleMusic<'a>,
  pub frame_times: &'a Mutex<GameFrameTimes>,
  /// Shared, as a line answered later (`goto`) stands the free camera once the loop answers it.
  pub viewpoint: &'a Arc<GameViewpoint>,
}
