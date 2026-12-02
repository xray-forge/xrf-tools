use std::time::Instant;

use serde_json::{Value, json};
use xrf_game_loop::GameLoop;
use xrf_game_mcp::{GamePoseCamera, GameRequestKind};
use xrf_game_movement::{MovementCamera, MovementCommand, MovementHeading};
use xrf_math::glam::Vec3;

use crate::console::context::game_console_pace::GameConsolePace;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_control_stood::GameControlStood;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;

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
}

impl GameControlPose {
  /// Console word for the free camera.
  pub(crate) const FREE: &'static str = "free";

  /// Parses console arguments `<x> <y> <z> [<tx> <ty> <tz>] [free]`, the actor's camera unless `free`; bounds are
  /// checked when placed.
  pub(crate) fn read(line: &str) -> Result<Self, String> {
    let mut words: Vec<&str> = line.split_whitespace().collect();
    let camera: GamePoseCamera = if words.last().is_some_and(|word| word.eq_ignore_ascii_case(Self::FREE)) {
      words.pop();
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
          "A pose takes three numbers, where the camera stands, or six with the point it looks at, then {} or \
           nothing; {} given",
          Self::FREE,
          numbers.len()
        ));
      }
    };

    Ok(Self {
      position,
      target,
      camera,
    })
  }

  /// Returns why a coordinate exceeds the bridge's bound, in the bridge's words.
  pub(crate) fn check(&self) -> Option<String> {
    GameRequestKind::check_pose(self.position.iter().chain(self.target.iter().flatten()))
  }

  /// Places the camera at `now` in the game of `game_loop` (`None` while opening) through `viewpoint`, answering the
  /// bridge's JSON. The actor's pose is a loop command that moves a walking actor, noting a wait while paused or
  /// failing during a replay; a free camera's is taken at once. A failure is the reason alone.
  pub(crate) fn stand(
    &self,
    game_loop: Option<&GameLoop<GameState>>,
    viewpoint: &GameViewpoint,
    now: Instant,
  ) -> Result<Value, String> {
    let game_loop: &GameLoop<GameState> = game_loop.ok_or(GameControlRead::OPENING)?;
    let stood: GameControlStood<()> = self.stand_camera(game_loop, viewpoint, now, |command| {
      game_loop
        .send(command)
        .map_err(|refusal| format!("Not taken: {refusal}"))
    })?;
    let followed: GameFollowed = viewpoint.get_followed();
    let taken: Option<&str> =
      (stood.sent.is_some() && game_loop.get_snapshots().is_paused()).then_some(GameConsolePace::TAKEN_LATER);

    Ok(json!({
      "positionM": self.position,
      "targetM": self.target,
      "taken": taken,
      "camera": self.camera,
      "view": followed.get_name(),
    }))
  }

  /// Places the checked camera at `now` through `viewpoint`: a free camera at once, or the actor's pose handed to
  /// `send`, the look turning once `send` accepts it. Returns the camera placed and `send`'s answer, or why not.
  pub(crate) fn stand_camera<T>(
    &self,
    game_loop: &GameLoop<GameState>,
    viewpoint: &GameViewpoint,
    now: Instant,
    send: impl FnOnce(GameCommand) -> Result<T, String>,
  ) -> Result<GameControlStood<T>, String> {
    if let Some(reason) = self.check() {
      return Err(reason);
    }

    let position: Vec3 = Vec3::from(self.position);
    let camera: MovementCamera = match self.target {
      Some(target) => MovementCamera::looking_at(position, Vec3::from(target)),
      None => MovementCamera::facing(position, Self::get_view_heading(game_loop, viewpoint, now)),
    };
    let sent: Option<T> = match self.camera {
      GamePoseCamera::Free => {
        viewpoint.stand_free(camera, now);

        None
      }
      GamePoseCamera::Actor => {
        let sent: T = send(GameCommand::Movement(MovementCommand::SetCamera(camera)))?;

        viewpoint.get_look().face(camera.get_heading());

        Some(sent)
      }
    };

    Ok(GameControlStood { camera, sent })
  }

  /// Returns the view's heading at `now`: its drawn camera, else the actor's look before the first frame.
  fn get_view_heading(game_loop: &GameLoop<GameState>, viewpoint: &GameViewpoint, now: Instant) -> MovementHeading {
    viewpoint
      .read_camera(game_loop.get_snapshots(), now)
      .map_or_else(|| viewpoint.get_look().get(), |camera| camera.get_heading())
  }
}
