use xrf_game_console::{ConsoleCommand, ConsoleRegistry};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::console::game_console_switch::GameConsoleSwitch;

/// Console commands for the view and free camera placement. They belong to presentation, so they are not recorded and
/// work while paused or replaying; the actor's `pose` is the tools' (`GamePoseCommands`). The View menu and Escape run
/// `free_camera` as lines.
pub(crate) struct GameCameraCommands;

impl GameCameraCommands {
  /// Free camera command.
  pub(crate) const FREE_CAMERA: &'static str = "free_camera";

  /// Line starting free camera flight.
  pub(crate) const ENTER: &'static str = "free_camera on";

  /// Line ending free camera flight, as Escape runs it.
  pub(crate) const LEAVE: &'static str = "free_camera off";

  /// Registers camera commands.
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
    registry.register(ConsoleCommand::new(
      "goto",
      "<id>",
      "stands the free camera a few metres off an object of the actor's level, looking at it, at its holder's place \
       where another holds it; the actor stands where it was",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| {
        state.with_camera(|camera| camera.go_to(argument.unwrap_or_default()))
      },
    ));
  }
}
