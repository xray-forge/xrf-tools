use std::time::Instant;

use serde_json::{Value, json};
use xrf_game_loop::GameLoop;
use xrf_game_mcp::GamePoseCamera;
use xrf_game_movement::{MovementCamera, MovementCommand};
use xrf_math::glam::Vec3;

use crate::console::lent::game_console_pace::GameConsolePace;
use crate::control::game_control_read::GameControlRead;
use crate::state::game_command::GameCommand;
use crate::state::game_state::GameState;
use crate::view::game_followed::GameFollowed;
use crate::view::game_viewpoint::GameViewpoint;

/// The bridge's pose: which camera stands where, looking at what, in the engine's space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GameControlPose {
  pub position: [f32; 3],
  pub target: [f32; 3],
  pub camera: GamePoseCamera,
}

impl GameControlPose {
  /// The furthest from the level's origin a pose stands, metres along any axis: well past any level.
  pub(crate) const MOST_COORDINATE: f32 = 100_000.0;

  /// Stands the pose's camera at `now` in the game whose loop is `game_loop`, none while it opens, through `viewpoint`,
  /// answering the pose and what the view follows. The actor's is the loop's command, a walking actor moved with it,
  /// answered with that the tick taking it waits for the game to step again where it is paused, or why the loop did not
  /// take it (a replay lets it go); a free camera's is presentation's, taken at once, paused or replaying, its flight
  /// started where none flies. A failure is the reason alone, which the bridge names as an error itself; a coordinate
  /// that is no finite number within [`Self::MOST_COORDINATE`] is refused before anything is stood.
  pub(crate) fn stand(
    &self,
    game_loop: Option<&GameLoop<GameState>>,
    viewpoint: &GameViewpoint,
    now: Instant,
  ) -> Result<Value, String> {
    self.check()?;

    let game_loop: &GameLoop<GameState> = game_loop.ok_or(GameControlRead::OPENING)?;
    let camera: MovementCamera = MovementCamera::looking_at(Vec3::from(self.position), Vec3::from(self.target));
    let mut answer: Value = json!({ "position": self.position, "target": self.target });

    match self.camera {
      GamePoseCamera::Free => viewpoint.stand_free(camera, now),
      GamePoseCamera::Actor => {
        game_loop
          .send(GameCommand::Movement(MovementCommand::SetCamera(camera)))
          .map_err(|refusal| format!("Not taken: {refusal}"))?;
        // Taken, the look faces the pose's way, as the simulation does with the camera.
        viewpoint.get_look().face(camera.get_heading());

        if game_loop.get_feed().is_paused() {
          answer["taken"] = json!(GameConsolePace::TAKEN_LATER);
        }
      }
    }

    let followed: GameFollowed = viewpoint.get_followed();

    answer["camera"] = json!(self.camera);
    answer["view"] = json!(followed.get_name());

    Ok(answer)
  }

  /// Why the pose cannot be stood, none where every coordinate is a finite number within [`Self::MOST_COORDINATE`].
  fn check(&self) -> Result<(), String> {
    let is_bounded: bool = self
      .position
      .iter()
      .chain(&self.target)
      .all(|coordinate| coordinate.is_finite() && coordinate.abs() <= Self::MOST_COORDINATE);

    if is_bounded {
      return Ok(());
    }

    Err(format!(
      "a pose's position and target must be finite numbers of at most {} m either way",
      Self::MOST_COORDINATE
    ))
  }
}
