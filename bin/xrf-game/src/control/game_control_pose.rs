use std::time::Instant;

use serde_json::{Value, json};
use xrf_game_loop::GameLoop;
use xrf_game_movement::{MovementCamera, MovementCommand, MovementHeading};
use xrf_game_wire::{GamePoseCamera, GameRequestKind};
use xrf_math::glam::Vec3;

use crate::console::context::game_console_pace::GameConsolePace;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_control_stood::GameControlStood;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::view::game_camera_manager::GameCameraManager;
use crate::view::game_view_target::GameViewTarget;

/// Pose from the bridge or the console `pose` line: camera, position and target in engine space. Both place it through
/// [`Self::stand_camera`] within the bridge's bounds (`GameRequestKind::check_pose`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameControlPose {
  /// Camera position in metres.
  pub position: [f32; 3],
  /// Look target in metres; `None` keeps the view's heading.
  pub target: Option<[f32; 3]>,
  /// Camera to place.
  pub camera: GamePoseCamera,
  /// Whether the view is covered across the jump, black until it settles (`GameCameraManager::cover`).
  pub is_covered: bool,
}

impl GameControlPose {
  /// Console word for the free camera.
  pub(crate) const FREE: &'static str = "free";
  /// Console word for a covered jump.
  pub(crate) const FADE: &'static str = "fade";

  /// Parses console arguments `<x> <y> <z> [<tx> <ty> <tz>] [free] [fade]`, the actor's camera unless `free`, the
  /// view covered across the jump with `fade`; bounds are checked when placed.
  pub(crate) fn read(line: &str) -> Result<Self, String> {
    let mut words: Vec<&str> = line.split_whitespace().collect();
    let is_covered: bool = Self::take_word(&mut words, Self::FADE);
    let camera: GamePoseCamera = if Self::take_word(&mut words, Self::FREE) {
      GamePoseCamera::Free
    } else {
      GamePoseCamera::Actor
    };
    let numbers: Vec<f32> = words
      .iter()
      .map(|word| {
        word
          .parse::<f32>()
          .map_err(|_| format!("'{word}' is no number: a pose takes x y z, then a target's, in metres"))
      })
      .collect::<Result<Vec<f32>, String>>()?;
    let (position, target): ([f32; 3], Option<[f32; 3]>) = match numbers.as_slice() {
      [x, y, z] => ([*x, *y, *z], None),
      [x, y, z, tx, ty, tz] => ([*x, *y, *z], Some([*tx, *ty, *tz])),
      _ => {
        return Err(format!(
          "A pose takes three numbers, where the camera stands, or six with the point it looks at, then {}, {} or \
           nothing; {} given",
          Self::FREE,
          Self::FADE,
          numbers.len()
        ));
      }
    };

    Ok(Self {
      position,
      target,
      camera,
      is_covered,
    })
  }

  /// Takes `word` from the end of `words`, answering whether it stood there.
  fn take_word(words: &mut Vec<&str>, word: &str) -> bool {
    let is_last: bool = words.last().is_some_and(|last| last.eq_ignore_ascii_case(word));

    if is_last {
      words.pop();
    }

    is_last
  }

  /// Returns why a coordinate exceeds the bridge's bound, in the bridge's words.
  pub(crate) fn check(&self) -> Option<String> {
    GameRequestKind::check_pose(self.position.iter().chain(self.target.iter().flatten()))
  }

  /// Places the camera at `now` in the game of `game_loop` (`None` while opening) through `camera_manager`, answering
  /// the bridge's JSON. The actor's pose is a loop command that moves a walking actor, noting a wait while paused or
  /// failing during a replay; a free camera's is taken at once. A failure is the reason alone.
  pub(crate) fn stand(
    &self,
    game_loop: Option<&GameLoop<GameState>>,
    camera_manager: &GameCameraManager,
    now: Instant,
  ) -> Result<Value, String> {
    let game_loop: &GameLoop<GameState> = game_loop.ok_or(GameControlRead::NO_LOOP)?;
    let stood: GameControlStood<()> = self.stand_camera(game_loop, camera_manager, now, |command| {
      game_loop
        .send(command)
        .map_err(|refusal| format!("Not taken: {refusal}"))
    })?;
    let view_target: GameViewTarget = camera_manager.get_view_target();
    let taken: Option<&str> =
      (stood.sent.is_some() && game_loop.get_snapshots().is_paused()).then_some(GameConsolePace::TAKEN_LATER);

    Ok(json!({
      "positionM": self.position,
      "targetM": self.target,
      "taken": taken,
      "camera": self.camera,
      "view": view_target.get_name(),
    }))
  }

  /// Places the checked camera at `now` through `camera_manager`: a free camera at once, or the actor's pose handed to
  /// `send`, the control rotation turning once `send` accepts it, the view covered from before the jump where asked.
  /// Returns the camera placed and `send`'s answer, or why not.
  pub(crate) fn stand_camera<T>(
    &self,
    game_loop: &GameLoop<GameState>,
    camera_manager: &GameCameraManager,
    now: Instant,
    send: impl FnOnce(GameCommand) -> Result<T, String>,
  ) -> Result<GameControlStood<T>, String> {
    if let Some(reason) = self.check() {
      return Err(reason);
    }

    let position: Vec3 = Vec3::from(self.position);
    let camera: MovementCamera = match self.target {
      Some(target) => MovementCamera::looking_at(position, Vec3::from(target)),
      None => MovementCamera::facing(position, Self::get_view_heading(game_loop, camera_manager, now)),
    };
    // Before the jump, so the view's next jump the cover takes for its own is this one.
    if self.is_covered {
      camera_manager.cover(now);
    }

    let sent: Option<T> = match self.camera {
      GamePoseCamera::Free => {
        camera_manager.stand_free(camera, now);

        None
      }
      GamePoseCamera::Actor => {
        let sent: T = send(GameCommand::Movement(MovementCommand::SetCamera(camera))).inspect_err(|_| {
          if self.is_covered {
            camera_manager.withdraw_cover();
          }
        })?;

        camera_manager.get_control_rotation().face(camera.get_heading());

        Some(sent)
      }
    };

    Ok(GameControlStood { camera, sent })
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
