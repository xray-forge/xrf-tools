use std::time::Instant;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandAnswering, CommandArguments, CommandDeclaration, CommandExposure, Development};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::commands::camera::game_camera_pose::GameCameraPose;
use crate::console::commands::camera::game_camera_pose_answer::GameCameraPoseAnswer;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// Arguments of `camera pose`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameCameraPoseArguments {
  /// Position of the camera: x y z, in metres in engine space
  #[argument(
    min = -GameCameraPoseCommand::MOST_COORDINATE,
    max = GameCameraPoseCommand::MOST_COORDINATE,
    usage = "<x> <y> <z>"
  )]
  pub(crate) position: [f32; 3],
  /// Point the camera looks at: x y z, in metres in engine space; the view's direction is kept by default
  #[argument(
    min = -GameCameraPoseCommand::MOST_COORDINATE,
    max = GameCameraPoseCommand::MOST_COORDINATE,
    usage = "[<tx> <ty> <tz>]"
  )]
  pub(crate) target: Option<[f32; 3]>,
  /// Places the free camera instead of the actor, starting it as `camera free on` does if needed. It moves at once,
  /// even while paused or in a replay, and sends the loop nothing. Streaming, the sound's listener and picking follow
  /// the free camera. A-Life still switches objects by the actor, so objects beyond its offline distance from the actor
  /// are not drawn. `camera free off` returns the view to the actor. False by default
  #[argument(keyword)]
  pub(crate) free: bool,
  /// Keeps the view black until the renderer reports the place drawn whole, for at most 1 s, then fades back in. The
  /// jump is drawn as a cut even over a short distance. False by default
  #[argument(keyword)]
  pub(crate) fade: bool,
}

/// `camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]`: moves the actor or the free camera.
///
/// Agents call it as `pose` (the bridge's `game_pose` tool). The actor's pose is a recorded loop command, answered at
/// the tick that takes it; the free camera is presentation's and answers at once.
pub(crate) struct GameCameraPoseCommand;

impl GameCameraPoseCommand {
  /// Largest distance of a position or target from the origin on each axis, in metres.
  pub(crate) const MOST_COORDINATE: f32 = 100_000.0;
}

impl CommandDeclaration for GameCameraPoseCommand {
  const NAME: &'static str = "pose";
  const GROUP: Option<&'static str> = Some(GameCameraCommands::CAMERA);
  const ABOUT: &'static str = "places the actor at x y z, in metres in engine space, facing the target or as the view \
    faces. A walking actor stops there. The move is a recorded command: it answers at the tick that takes it, or at \
    once while paused, before the next step takes it. A replay refuses it. With free, places the free camera instead, \
    at once, and the actor does not move. With fade, the view stays black until the place is drawn whole, for at most \
    1 s";
  const EXPOSURE: Option<CommandExposure> = Some(CommandExposure { call: "pose" });

  type Availability = Development;
  type Arguments = GameCameraPoseArguments;
}

impl CommandAnswering for GameCameraPoseCommand {
  type Answer = GameCameraPoseAnswer;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameCameraPoseCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameCameraPoseArguments) -> ConsoleReply {
    GameCameraPose::from(arguments).stand(state, Instant::now())
  }
}
