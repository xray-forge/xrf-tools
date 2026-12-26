use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `camera free`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub struct GameCameraFreeArguments {
  /// Whether the free camera flies; switches by default
  pub switch: Option<bool>,
}

/// `camera free [on|off]`: flies the free camera from the current view, or follows the actor again.
///
/// The actor stands still meanwhile. The View menu runs it as a line, and so does Escape in flight.
pub struct GameCameraFreeCommand;

impl CommandDeclaration for GameCameraFreeCommand {
  const NAME: &'static str = "free";
  const GROUP: Option<&'static str> = Some(GameCameraCommands::CAMERA);
  const ABOUT: &'static str = "switches between a free camera, which leaves the actor in place, and the actor's view";

  type Availability = Development;
  type Arguments = GameCameraFreeArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameCameraFreeCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameCameraFreeArguments) -> ConsoleReply {
    state.with_camera(|camera| camera.switch(arguments.switch))
  }
}
