use std::time::Instant;

use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_contract::MovementHeading;
use xrf_game_loop::GameLoop;
use xrf_game_movement::MovementCamera;
use xrf_game_server::GameServerLine;
use xrf_game_state::{GameCommand, GameState, GameWorldCommand};
use xrf_math::glam::Vec3;

use crate::console::commands::camera::game_camera_pose_answer::GameCameraPoseAnswer;
use crate::console::commands::camera::game_camera_pose_command::{GameCameraPoseArguments, GameCameraPoseCommand};
use crate::console::game_console_state::GameConsoleState;
use crate::view::game_camera_manager::GameCameraManager;

/// The pose `camera pose` stands, read from its arguments whether a console line or a call of its exposure (the
/// bridge's `game_pose`) gave them: camera position and target in engine space, which camera, and whether the jump is
/// covered. Its bounds were held as the arguments were read (`GameCameraPoseCommand::MOST_COORDINATE`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameCameraPose {
  /// Camera position in metres.
  pub(crate) position: [f32; 3],
  /// Look target in metres; `None` keeps the view's heading.
  pub(crate) target: Option<[f32; 3]>,
  /// Whether the free camera stands there rather than the actor.
  pub(crate) is_free: bool,
  /// Whether the view is covered across the jump, black until it settles (`GameCameraManager::cover`).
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
  /// Stands the camera at `now` in the game `state` lends: the free camera at once, answered at once, paused or
  /// replaying; or the actor's pose sent as a recorded loop command (`GameServerLine::send_taken`), answered at the
  /// tick taking it, at once while paused and refused during a replay, the control rotation turning once the loop's
  /// channel takes it. Where asked, the view is covered from before the jump, the cover withdrawn for a pose refused.
  /// Each answer carries `camera pose`'s typed answer (`GameCameraPoseAnswer`), the actor's with the tick taking it.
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

    // Before the jump, so the view's next jump the cover takes for its own is this one.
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
        .send_taken(GameCommand::World(GameWorldCommand::Pose(camera)), move |tick| {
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

  /// `camera pose`'s typed answer to this pose, taken at tick `taken` where the loop took it, the view following what
  /// `camera_manager` names as it stands.
  fn create_answer(&self, taken: Option<u64>, camera_manager: &GameCameraManager) -> GameCameraPoseAnswer {
    GameCameraPoseAnswer {
      position: self.position,
      target: self.target,
      free: self.is_free,
      taken,
      view: String::from(camera_manager.get_view_target().get_name()),
    }
  }

  /// Returns the view's heading at `now`: its drawn camera, else the actor's control rotation before the first frame.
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
