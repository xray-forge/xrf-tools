use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `camera goto` takes: the object to stand the free camera off.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameCameraGotoArguments {
  /// The object's id, as find and the A-Life and inspector panels write it
  pub(crate) id: u64,
}

/// `camera goto <id>`, a verb of the camera group: stands the free camera a few metres off an object of the actor's
/// level once the loop says where it is shown, the actor standing where it was.
pub(crate) struct GameCameraGotoCommand;

impl CommandDeclaration for GameCameraGotoCommand {
  const NAME: &'static str = "goto";
  const GROUP: Option<&'static str> = Some(GameCameraCommands::CAMERA);
  const ABOUT: &'static str = "stands the free camera a few metres off an object of the actor's level, looking at it, \
    at its holder's place where another holds it; the actor stands where it was";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameCameraGotoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameCameraGotoCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameCameraGotoArguments) -> ConsoleReply {
    state.with_camera(|camera| camera.go_to(arguments.id))
  }
}
