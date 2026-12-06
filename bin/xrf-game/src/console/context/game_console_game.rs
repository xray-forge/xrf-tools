use std::sync::{Arc, Mutex};

use xrf_game_loop::GameLoop;

use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::render::game_frame_times::GameFrameTimes;
use crate::state::game_state::GameState;
use crate::view::game_camera_manager::GameCameraManager;

/// Running game lent to a console line: loop, weather, level music, view, frame times, view target and A-Life history.
pub(crate) struct GameConsoleGame<'a> {
  pub game_loop: &'a GameLoop<GameState>,
  pub alife_history: &'a GameAlifeHistory,
  pub weather: GameConsoleWeather<'a>,
  pub music: GameConsoleMusic<'a>,
  pub frame_times: &'a Mutex<GameFrameTimes>,
  /// Shared, since `goto` places the free camera once the loop answers.
  pub camera_manager: &'a Arc<GameCameraManager>,
}
