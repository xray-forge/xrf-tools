use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `camera free` takes: whether to fly a camera of its own or follow the actor, switched with none.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameCameraFreeArguments {
  /// Fly a camera of its own on or follow the actor off; switched with none
  pub(crate) switch: Option<bool>,
}

/// `camera free [on|off]`, a verb of the camera group: flies a camera of its own from the view, the actor standing, or
/// follows the actor again. The View menu and Escape in flight run it as lines; only a cheat starts a flight.
pub(crate) struct GameCameraFreeCommand;

impl CommandDeclaration for GameCameraFreeCommand {
  const NAME: &'static str = "free";
  const GROUP: Option<&'static str> = Some(GameCameraCommands::CAMERA);
  const ABOUT: &'static str =
    "flies a camera of its own from the view, the actor standing, or follows the actor again; switches with none";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameCameraFreeArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameCameraFreeCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameCameraFreeArguments) -> ConsoleReply {
    state.with_camera(|camera| camera.switch(arguments.switch))
  }
}
