use serde::{Deserialize, Serialize};

use crate::wire::game_input::GameInput;
use crate::wire::game_pose_camera::GamePoseCamera;
use crate::wire::game_read_subject::GameReadSubject;
use crate::wire::game_wait_request::GameWaitRequest;

/// What a request asks of the game, named by its line's `kind`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum GameRequestKind {
  /// Reads what a developer panel shows, as JSON, its subject's `what` and arguments beside the kind.
  Read {
    #[serde(flatten)]
    subject: GameReadSubject,
  },
  /// Stands `camera`, the actor's unless given, at `position` looking at `target`, in the engine's space.
  Pose {
    position: [f32; 3],
    target: [f32; 3],
    #[serde(default)]
    camera: GamePoseCamera,
  },
  /// Plays `inputs` into the game in order, after any played before; answered once the last is delivered.
  Input { inputs: Vec<GameInput> },
  /// Runs `line` in the game's console, as typed into its drawer, answered with the console's lines.
  Console { line: String },
  /// Waits for its goal, the request's `goal` and arguments, `timeout_ms` and `console` beside the kind, answered once
  /// met or failed: at its timeout, or at once where the loop stands still short of a tick or time goal, or stopped.
  Wait(GameWaitRequest),
  /// Reads the window's next frame back and writes it to a PNG file, answered with its path.
  Capture,
  /// Quits the game as its close button does.
  Quit,
}
