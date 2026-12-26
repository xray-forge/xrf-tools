use serde::{Deserialize, Serialize};
use xrf_game_command::CommandAnswer;

/// Typed answer of `camera pose`, the structured content of the bridge's `game_pose`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandAnswer)]
pub(crate) struct GameCameraPoseAnswer {
  /// Position of the camera: x y z, in metres in engine space
  pub(crate) position: [f32; 3],
  /// Point the camera looks at: x y z, in metres in engine space; null when the view's direction was kept
  pub(crate) target: Option<[f32; 3]>,
  /// Whether the free camera was placed instead of the actor
  pub(crate) free: bool,
  /// Tick that took the actor's pose, before its step; wait for it with game_wait's `tick`. Null for the free camera,
  /// which moves at once, and while paused, when the next step takes the pose
  pub(crate) taken: Option<u64>,
  /// Camera the view now follows: `actor` or `free`
  pub(crate) view: String,
}
