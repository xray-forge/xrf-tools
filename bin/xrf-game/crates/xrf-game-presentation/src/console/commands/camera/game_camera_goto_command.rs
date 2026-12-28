use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `camera goto`.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameCameraGotoArguments {
  /// Id of the object, as `find` and the A-Life and inspector panels show it, its placement key or its story id
  pub(crate) object: String,
}

/// `camera goto <object>`: places the free camera a few metres off an object of the actor's level.
///
/// It answers once the loop reports where the object is shown. The actor stays where it was.
pub(crate) struct GameCameraGotoCommand;

impl CommandDeclaration for GameCameraGotoCommand {
  const NAME: &'static str = "goto";
  const GROUP: Option<&'static str> = Some(GameCameraCommands::CAMERA);
  const ABOUT: &'static str = "places the free camera a few metres from an object of the actor's level, looking at \
    it. An object held by another is viewed at its holder. The actor does not move";

  type Availability = Development;
  type Arguments = GameCameraGotoArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameCameraGotoCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameCameraGotoArguments) -> ConsoleReply {
    state.with_camera(|camera| camera.go_to(&arguments.object))
  }
}
