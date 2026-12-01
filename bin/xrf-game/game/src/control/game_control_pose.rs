use std::time::Instant;

use serde_json::{Value, json};
use xrf_game_loop::GameLoop;
use xrf_game_mcp::{GamePoseCamera, GameRequestKind};
use xrf_game_movement::{MovementCamera, MovementCommand, MovementHeading};
use xrf_math::glam::Vec3;

use crate::console::lent::game_console_pace::GameConsolePace;
use crate::control::game_control_read::GameControlRead;
use crate::control::game_control_stood::GameControlStood;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;

/// A pose, the bridge's or the console's `pose` line's: which camera stands where, looking at what, in the engine's
/// space. Both stand it through [`Self::stand_camera`], held to the bridge's bounds (`GameRequestKind::check_pose`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameControlPose {
  /// Where the camera stands, in metres.
  pub position: [f32; 3],
  /// The point it looks at, in metres; none for a line that names none, which faces as the view faces.
  pub target: Option<[f32; 3]>,
  /// Which camera stands there.
  pub camera: GamePoseCamera,
}

impl GameControlPose {
  /// The console line's word for the free camera, the bridge's `camera` `free`.
  pub(crate) const FREE: &'static str = "free";

  /// The pose a console line's arguments name: `<x> <y> <z> [<tx> <ty> <tz>] [free]`, the actor's unless `free` ends
  /// it; why not where it names no such pose. Its bounds are checked as it is stood.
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

  /// Why the pose cannot be stood, none where every coordinate is within the bridge's bound, in the bridge's words.
  pub(crate) fn check(&self) -> Option<String> {
    GameRequestKind::check_pose(self.position.iter().chain(self.target.iter().flatten()))
  }

  /// Stands the pose's camera at `now` in the game whose loop is `game_loop`, none while it opens, through `viewpoint`,
  /// answering the bridge's JSON: the pose and what the view follows. The actor's is the loop's command, a walking
  /// actor moved with it, answered with that the tick taking it waits for the game to step again where it is paused,
  /// or why the loop did not take it (a replay lets it go); a free camera's is presentation's, taken at once, paused or
  /// replaying, its flight started where none flies. A failure is the reason alone, which the bridge says the game
  /// refused.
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
      (stood.sent.is_some() && game_loop.get_feed().is_paused()).then_some(GameConsolePace::TAKEN_LATER);

    Ok(json!({
      "positionM": self.position,
      "targetM": self.target,
      "taken": taken,
      "camera": self.camera,
      "view": followed.get_name(),
    }))
  }

  /// Stands the pose's camera at `now` in the game whose loop is `game_loop`, through `viewpoint`, once it is checked
  /// within its bounds: a free camera's at once, its flight started where none flies, nothing sent; the actor's handed
  /// to `send` as the loop's command, the look facing its way once `send` answers it handed over, as the simulation
  /// faces the camera. Answers the camera stood and what `send` answered, or why not.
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

  /// Which way the view faces at `now`: the camera it is drawn through, else the actor's look before the first frame.
  fn get_view_heading(game_loop: &GameLoop<GameState>, viewpoint: &GameViewpoint, now: Instant) -> MovementHeading {
    viewpoint
      .read_camera(game_loop.get_feed(), now)
      .map_or_else(|| viewpoint.get_look().get(), |camera| camera.get_heading())
  }
}
