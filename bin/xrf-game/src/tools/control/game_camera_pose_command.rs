use std::time::Instant;

use serde::{Deserialize, Serialize};
use xrf_game_console::{ConsoleAnswer, ConsoleDeclaration, ConsoleReply};
use xrf_game_wire::{CommandArguments, CommandAvailability, CommandDeclaration, GamePoseCamera, GameRequestKind};

use crate::console::commands::camera::game_camera_commands::GameCameraCommands;
use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::control::game_control_pose::GameControlPose;
use crate::tools::control::game_control_stood::GameControlStood;

/// What `camera pose` takes: where the camera stands, the point it looks at, which camera, and whether the jump is
/// covered.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, CommandArguments)]
pub(crate) struct GameCameraPoseArguments {
  /// Where the camera stands, x y z in metres, as the bridge's pose
  #[argument(
    min = -GameRequestKind::MOST_COORDINATE,
    max = GameRequestKind::MOST_COORDINATE,
    usage = "<x> <y> <z>"
  )]
  pub(crate) position: [f32; 3],
  /// The point it looks at, x y z in metres; as the view faces unless given
  #[argument(
    min = -GameRequestKind::MOST_COORDINATE,
    max = GameRequestKind::MOST_COORDINATE,
    usage = "[<tx> <ty> <tz>]"
  )]
  pub(crate) target: Option<[f32; 3]>,
  /// The free camera stands there instead of the actor, which stands where it was
  #[argument(keyword)]
  pub(crate) free: bool,
  /// The view black across the jump until it is drawn whole, at most 1 s
  #[argument(keyword)]
  pub(crate) fade: bool,
}

/// `camera pose <x> <y> <z> [<tx> <ty> <tz>] [free] [fade]`, a verb of the camera group: stands the actor or the free
/// camera as the bridge's pose does, with its code and bounds (`GameControlPose::stand_camera`): the actor's a recorded
/// loop command answered at its tick or at once while paused, the free camera's presentation alone, answered at once.
pub(crate) struct GameCameraPoseCommand;

impl GameCameraPoseCommand {
  /// The pose `arguments` name, the actor's camera unless free.
  pub(crate) fn create_pose(arguments: GameCameraPoseArguments) -> GameControlPose {
    GameControlPose {
      position: arguments.position,
      target: arguments.target,
      camera: if arguments.free {
        GamePoseCamera::Free
      } else {
        GamePoseCamera::Actor
      },
      is_covered: arguments.fade,
    }
  }
}

impl CommandDeclaration for GameCameraPoseCommand {
  const NAME: &'static str = "pose";
  const GROUP: Option<&'static str> = Some(GameCameraCommands::CAMERA);
  const ABOUT: &'static str = "stands the actor at x y z in metres, looking at the target or as the view faces, as a \
    recorded command; with free, the free camera instead, the actor standing where it was; with fade, the view black \
    across the jump until it is drawn whole, at most 1 s; as the bridge's pose, to its bounds";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = GameCameraPoseArguments;
}

impl ConsoleDeclaration<GameConsoleFamily> for GameCameraPoseCommand {
  fn run(state: &mut GameConsoleState<'_>, arguments: GameCameraPoseArguments) -> ConsoleReply {
    let pose: GameControlPose = Self::create_pose(arguments);
    let Some(game) = state.game.as_ref() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameConsoleState::NO_GAME));
    };
    let [x, y, z] = pose.position;
    let done: String = format!("Actor stood at x {x:.1} y {y:.1} z {z:.1}");
    let stood: Result<GameControlStood<ConsoleReply>, String> = pose.stand_camera(
      game.game_loop,
      game.camera_manager,
      Instant::now(),
      |command| match state.send(command, &done) {
        ConsoleReply::Now(answer) if answer.is_failed => Err(answer.lines.join(" ")),
        reply => Ok(reply),
      },
    );

    match stood {
      Ok(GameControlStood { sent: Some(reply), .. }) => reply,
      Ok(GameControlStood { camera, sent: None }) => ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!(
        "Free camera at x {:.1} y {:.1} z {:.1}; the actor stands where it was",
        camera.position.x, camera.position.y, camera.position.z
      )])),
      Err(reason) => ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    }
  }
}
