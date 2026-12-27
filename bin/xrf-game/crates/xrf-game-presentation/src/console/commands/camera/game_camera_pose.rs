use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_contract::MovementHeading;
use xrf_game_loop::GameLoop;
use xrf_game_movement::MovementCamera;
use xrf_game_server::GameServerLine;
use xrf_game_state::{GameCommandKind, GameState, GameWorldCommand};
use xrf_math::glam::Vec3;

use crate::console::commands::camera::game_camera_pose_answer::GameCameraPoseAnswer;
use crate::console::commands::camera::game_camera_pose_command::{GameCameraPoseArguments, GameCameraPoseCommand};
use crate::console::game_console_state::GameConsoleState;
use crate::view::game_camera_manager::GameCameraManager;

/// Pose requested by `camera pose`, from a console line or from the bridge's `game_pose`, in engine space.
///
/// Its bounds were checked when the arguments were read (`GameCameraPoseCommand::MOST_COORDINATE`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameCameraPose {
  /// Camera position in metres.
  pub(crate) position: [f32; 3],
  /// Look target in metres, or `None` to keep the view's heading.
  pub(crate) target: Option<[f32; 3]>,
  /// Whether to place the free camera rather than the actor.
  pub(crate) is_free: bool,
  /// Whether the view stays black across the jump until it settles (`GameCameraManager::cover`).
  pub(crate) is_covered: bool,
}

impl From<GameCameraPoseArguments> for GameCameraPose {
  fn from(arguments: GameCameraPoseArguments) -> Self {
    Self {
      position: arguments.position,
      target: arguments.target,
      is_free: arguments.free,
      is_covered: arguments.fade,
    }
  }
}

impl GameCameraPose {
  /// Moves the camera at `now`, answering with a `GameCameraPoseAnswer`.
  ///
  /// The free camera moves at once, also while paused or replaying. The actor's pose is a recorded loop command
  /// (`GameServerLine::send_taken`), answered at the tick that takes it, at once while paused, and refused during a
  /// replay. The control rotation turns once the command is sent.
  ///
  /// A requested cover starts before the jump and is withdrawn when the pose is refused.
  pub(crate) fn stand(&self, state: &mut GameConsoleState<'_>, now: Instant) -> ConsoleReply {
    let Some(game) = state.game.as_ref() else {
      return ConsoleReply::Now(ConsoleAnswer::fail(GameServerLine::NO_GAME));
    };
    let position: Vec3 = Vec3::from(self.position);
    let camera: MovementCamera = match self.target {
      Some(target) => MovementCamera::looking_at(position, Vec3::from(target)),
      None => MovementCamera::facing(
        position,
        Self::get_view_heading(game.server.game_loop, game.camera_manager, now),
      ),
    };

    // The cover takes the view's next jump as its own, so it must start before this one.
    if self.is_covered {
      game.camera_manager.cover(now);
    }

    let [x, y, z] = self.position;

    if self.is_free {
      game.camera_manager.stand_free(camera, now);

      return ConsoleReply::Now(ConsoleAnswer::answer::<GameCameraPoseCommand>(
        vec![format!(
          "Free camera at x {x:.1} y {y:.1} z {z:.1}; the actor stands where it was"
        )],
        &self.create_answer(None, game.camera_manager),
      ));
    }

    let line: String = format!("Actor stood at x {x:.1} y {y:.1} z {z:.1}");
    let answer: GameCameraPoseAnswer = self.create_answer(None, game.camera_manager);
    let reply: ConsoleReply =
      state
        .server
        .send_taken(GameCommandKind::World(GameWorldCommand::Pose(camera)), move |tick| {
          ConsoleAnswer::answer::<GameCameraPoseCommand>(
            vec![line.clone()],
            &GameCameraPoseAnswer {
              taken: tick,
              ..answer.clone()
            },
          )
        });

    match &reply {
      ConsoleReply::Now(answer) if answer.is_failed => {
        if self.is_covered {
          game.camera_manager.withdraw_cover();
        }
      }
      _ => game.camera_manager.get_control_rotation().face(camera.get_heading()),
    }

    reply
  }

  /// Creates the typed answer to this pose, with the tick `taken` that took it and the current view target.
  fn create_answer(&self, taken: Option<u64>, camera_manager: &GameCameraManager) -> GameCameraPoseAnswer {
    GameCameraPoseAnswer {
      position: self.position,
      target: self.target,
      free: self.is_free,
      taken,
      view: String::from(camera_manager.get_view_target().get_name()),
    }
  }

  /// Returns the heading of the drawn camera at `now`, or of the actor's control rotation before the first frame.
  fn get_view_heading(
    game_loop: &GameLoop<GameState>,
    camera_manager: &GameCameraManager,
    now: Instant,
  ) -> MovementHeading {
    camera_manager.read_camera(game_loop.get_snapshots(), now).map_or_else(
      || camera_manager.get_control_rotation().get(),
      |camera| camera.get_heading(),
    )
  }
}
