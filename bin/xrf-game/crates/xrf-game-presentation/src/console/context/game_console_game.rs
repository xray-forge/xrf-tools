use std::sync::{Arc, Mutex};

use xrf_game_server::GameServerGame;

use crate::console::context::game_console_music::GameConsoleMusic;
use crate::console::context::game_console_weather::GameConsoleWeather;
use crate::render::game_frame_times::GameFrameTimes;
use crate::view::game_camera_manager::GameCameraManager;

/// Running game lent to a console line: its simulation, weather, music, frame times and view target.
pub struct GameConsoleGame<'a> {
  /// Simulation, passed on to the server's line (`GameServerLine`).
  pub server: GameServerGame<'a>,
  pub(crate) weather: GameConsoleWeather<'a>,
  pub(crate) music: GameConsoleMusic<'a>,
  pub(crate) frame_times: &'a Mutex<GameFrameTimes>,
  /// Shared because `goto` places the free camera once the loop answers.
  pub(crate) camera_manager: &'a Arc<GameCameraManager>,
}
