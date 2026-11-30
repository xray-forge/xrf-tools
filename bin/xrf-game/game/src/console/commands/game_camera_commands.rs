use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;

/// The console's commands for what the view follows: presentation's, not the loop's, so none is recorded and each works
/// while the game is paused and during a replay. The tools bar's View menu and Escape run them as lines.
pub(crate) struct GameCameraCommands;

impl GameCameraCommands {
  /// The free camera's command.
  pub(crate) const FREE_CAMERA: &'static str = "free_camera";

  /// The line that starts a free camera's flight.
  pub(crate) const ENTER: &'static str = "free_camera on";

  /// The line that ends a free camera's flight, as Escape runs it.
  pub(crate) const LEAVE: &'static str = "free_camera off";

  /// Puts the camera's commands into `registry`.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(
      ConsoleCommand::new(
        Self::FREE_CAMERA,
        "[on|off]",
        "flies a camera of its own from the view, the actor standing, or follows the actor again; switches with none",
        |state: &mut GameConsoleState<'_>, argument: Option<&str>| state.with_camera(|camera| camera.switch(argument)),
      )
      .with_argument(GameConsoleSwitch::create_argument()),
    );
  }
}
