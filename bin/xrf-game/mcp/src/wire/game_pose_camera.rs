use serde::{Deserialize, Serialize};

/// Camera a pose moves: the actor's, taken by the loop as a recorded command, or a free camera, taken by presentation
/// at once and so usable while paused or replaying.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamePoseCamera {
  /// Actor camera, moving a walking actor with it.
  #[default]
  Actor,
  /// Free camera, started if none flies; the actor stays.
  Free,
}
