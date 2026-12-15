use std::time::Instant;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandAnswering, CommandArguments, CommandAvailability, CommandDeclaration, CommandExposure};
use xrf_game_console::{ConsoleDeclaration, ConsoleReply};

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::commands::camera::game_camera_pose::GameCameraPose;
use crate::console::commands::camera::game_camera_pose_answer::GameCameraPoseAnswer;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;

/// What `camera pose` takes: where the camera stands, the point it looks at, which camera, and whether the jump is
/// covered.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameCameraPoseArguments {
  /// Where the camera stands, x y z in metres in engine space
  #[argument(
    min = -GameCameraPoseCommand::MOST_COORDINATE,
    max = GameCameraPoseCommand::MOST_COORDINATE,
    usage = "<x> <y> <z>"
  )]
  pub(crate) position: [f32; 3],
  /// The point it looks at, x y z in metres in engine space; as the view faces unless given
  #[argument(
    min = -GameCameraPoseCommand::MOST_COORDINATE,
    max = GameCameraPoseCommand::MOST_COORDINATE,
    usage = "[<tx> <ty> <tz>]"
  )]
  pub(crate) target: Option<[f32; 3]>,
  /// The free camera stands there instead of the actor, which stands where it was: started where none flies, as
  /// `camera free on` starts it, and taken at once, while paused and in a replay too, sending the loop nothing.
  /// Streaming, the sound's listener and a pick follow it; A-Life's switch stays with the actor, so objects beyond its
  /// offline distance from the actor are not drawn; `camera free off` puts the view back on the actor. False unless
  /// given
  #[argument(keyword)]
  pub(crate) free: bool,
  /// The view black across the jump until the renderer reports the place drawn whole, at most 1 s, then fading back;
  /// drawn as a cut however short. False unless given
  #[argument(keyword)]
  pub(crate) fade: bool,
}

/// `camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]`, a verb of the camera group exposed to agents as the call
/// `pose` (the bridge's `game_pose` tool): stands the actor, a recorded loop command answered at the tick taking it, or
/// the free camera, presentation's alone and answered at once. A console line and a call's values reach the same `run`
/// (`GameCameraPose::stand`), each answering its typed answer beside its lines.
pub(crate) struct GameCameraPoseCommand;

impl GameCameraPoseCommand {
  /// The farthest a pose's position or target stands from the origin on each axis, in metres.
  pub(crate) const MOST_COORDINATE: f32 = 100_000.0;
}

impl CommandDeclaration for GameCameraPoseCommand {
  const NAME: &'static str = "pose";
  const GROUP: Option<&'static str> = Some(GameCameraCommands::CAMERA);
  const ABOUT: &'static str = "stands the actor at x y z in metres in engine space, looking at the target or as the \
    view faces, as a recorded command answered at the tick taking it, at once while paused (taken once the game steps) \
    and refused in a replay, a walking actor moved there and stopped; with free, the free camera instead, at once, the \
    actor standing where it was; with fade, the view black across the jump until it is drawn whole, at most 1 s";
  const EXPOSURE: Option<CommandExposure> = Some(CommandExposure { call: "pose" });
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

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
