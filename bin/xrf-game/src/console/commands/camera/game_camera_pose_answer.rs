use serde::{Deserialize, Serialize};
use xrf_game_command::CommandAnswer;

/// What `camera pose` answers beside its lines, the bridge's `game_pose` structured content: where the camera stood,
/// which, the tick that took the actor's pose and what the view follows. Answered when its lines are: the actor's
/// pose at the tick taking it, at once while paused and for the free camera.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, CommandAnswer)]
pub(crate) struct GameCameraPoseAnswer {
  /// Where the camera stands, x y z in metres in engine space
  pub(crate) position: [f32; 3],
  /// The point it looks at, x y z in metres in engine space; null where it faces as the view faced
  pub(crate) target: Option<[f32; 3]>,
  /// Whether the free camera stands there rather than the actor
  pub(crate) free: bool,
  /// The tick that took the actor's pose, before that tick's step, to wait on with game_wait's `tick`; null for the
  /// free camera, taken at once, and while paused, where the next step takes it
  pub(crate) taken: Option<u64>,
  /// What the view follows once stood: `actor` or `free`
  pub(crate) view: String,
}
