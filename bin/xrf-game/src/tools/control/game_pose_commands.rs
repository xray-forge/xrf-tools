use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, ConsoleCommand, ConsoleRegistry, ConsoleReply};

use crate::console::game_console_family::GameConsoleFamily;
use crate::console::game_console_state::GameConsoleState;
use crate::tools::control::game_control_pose::GameControlPose;
use crate::tools::control::game_control_stood::GameControlStood;

/// Console `pose`, standing the actor or the free camera as the bridge's pose does, with its code and bounds: the
/// actor's a recorded loop command, the free camera's presentation alone.
pub(crate) struct GamePoseCommands;

impl GamePoseCommands {
  /// Pose command.
  pub(crate) const POSE: &'static str = "pose";

  /// Registers the pose command.
  pub(crate) fn register(registry: &mut ConsoleRegistry<GameConsoleFamily>) {
    registry.register(ConsoleCommand::new(
      Self::POSE,
      "<x> <y> <z> [<tx> <ty> <tz>] [free] [fade]",
      "stands the actor at x y z in metres, looking at the target or as the view faces, as a recorded command; with \
       free, the free camera instead, the actor standing where it was; with fade, the view black across the jump \
       until it is drawn whole, at most 1 s; as the bridge's pose, to its bounds",
      |state: &mut GameConsoleState<'_>, argument: Option<&str>| Self::pose(state, argument.unwrap_or_default()),
    ));
  }

  /// Places the pose `line` names as the bridge does (`GameControlPose::stand_camera`): the actor's answered at its
  /// tick or at once while paused, a free camera's at once.
  fn pose(state: &GameConsoleState<'_>, line: &str) -> ConsoleReply {
    let pose: GameControlPose = match GameControlPose::read(line) {
      Ok(pose) => pose,
      Err(reason) => return ConsoleReply::Now(ConsoleAnswer::fail(reason)),
    };

    if let Some(reason) = pose.check() {
      return ConsoleReply::Now(ConsoleAnswer::fail(reason));
    }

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
