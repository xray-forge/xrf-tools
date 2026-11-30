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
  /// Where the camera stands, in metres.
  pub position: [f32; 3],
  /// The point it looks at, in metres.
  pub target: [f32; 3],
  /// Which camera stands there.
  pub camera: GamePoseCamera,
}

impl GameControlPose {
  /// Stands the pose's camera at `now` in the game whose loop is `game_loop`, none while it opens, through `viewpoint`,
  /// answering the pose and what the view follows. The actor's is the loop's command, a walking actor moved with it,
  /// answered with that the tick taking it waits for the game to step again where it is paused, or why the loop did not
  /// take it (a replay lets it go); a free camera's is presentation's, taken at once, paused or replaying, its flight
  /// started where none flies. A failure is the reason alone, which the bridge says the game refused; the pose's
  /// bounds were checked as the request was taken (`GameRequestKind::check`).
  pub(crate) fn stand(
    &self,
    game_loop: Option<&GameLoop<GameState>>,
    viewpoint: &GameViewpoint,
    now: Instant,
  ) -> Result<Value, String> {
    let game_loop: &GameLoop<GameState> = game_loop.ok_or(GameControlRead::OPENING)?;
    let camera: MovementCamera = MovementCamera::looking_at(Vec3::from(self.position), Vec3::from(self.target));
    let mut answer: Value = json!({ "positionM": self.position, "targetM": self.target, "taken": null });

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
}
