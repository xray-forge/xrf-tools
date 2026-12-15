use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::commands::camera::game_camera_free_command::GameCameraFreeCommand;
use crate::console::commands::camera::game_camera_goto_command::GameCameraGotoCommand;
use crate::console::game_console_family::GameConsoleFamily;

/// Console commands for the free camera. They belong to presentation, so they are not recorded and work while paused or
/// replaying; the group's `camera pose`, standing the actor too, is the tools' (`GameCameraPoseCommand`).
pub(crate) struct GameCameraCommands;

impl GameCameraCommands {
  /// The camera group's name: its verbs fly a free camera, stand it off an object and stand a pose; its name alone
  /// lists them.
  pub(crate) const CAMERA: &'static str = "camera";

  /// Registers camera commands.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::of::<GameCameraFreeCommand>());
    registry.register(ConsoleCommand::of::<GameCameraGotoCommand>());
  }
}
