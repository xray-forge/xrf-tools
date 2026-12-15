use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::camera::game_camera_free_command::GameCameraFreeCommand;
use crate::console::commands::camera::game_camera_goto_command::GameCameraGotoCommand;
use crate::console::commands::camera::game_camera_pose_command::GameCameraPoseCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for the camera, every one `Development`. The free camera belongs to presentation, so `camera free`,
/// `camera goto` and a free `camera pose` are not recorded and work while paused or replaying; `camera pose` of the
/// actor is a recorded loop command.
pub(crate) struct GameCameraCommands;

impl GameCameraCommands {
  /// The camera group's name: its verbs fly a free camera, stand it off an object and stand a pose; its name alone
  /// lists them.
  pub(crate) const CAMERA: &'static str = "camera";

  /// Registers camera commands, `camera pose` with its typed answer.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameCameraFreeCommand>());
    registry.register(ConsoleCommand::of::<GameCameraGotoCommand>());
    registry.register(ConsoleCommand::answering::<GameCameraPoseCommand>());
  }
}
