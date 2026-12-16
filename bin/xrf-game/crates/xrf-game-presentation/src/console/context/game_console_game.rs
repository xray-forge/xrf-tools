use std::sync::{Arc, Mutex};

use xrf_game_loop::GameLoop;
use xrf_game_server::GameAlifeHistory;
use xrf_game_state::GameState;

use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::render::game_frame_times::GameFrameTimes;
use crate::view::game_camera_manager::GameCameraManager;

/// Running game lent to a console line: loop, weather, level music, view, frame times, view target and A-Life history.
pub struct GameConsoleGame<'a> {
  /// Lent on to the server's line (`GameServerLine`), where commands reach it; the camera reads it beside its manager.
  pub game_loop: &'a GameLoop<GameState>,
  pub(crate) alife_history: &'a GameAlifeHistory,
  pub(crate) weather: GameConsoleWeather<'a>,
  pub(crate) music: GameConsoleMusic<'a>,
  pub(crate) frame_times: &'a Mutex<GameFrameTimes>,
  /// Shared, since `goto` places the free camera once the loop answers.
  pub(crate) camera_manager: &'a Arc<GameCameraManager>,
}
