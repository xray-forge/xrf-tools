use serde::{Deserialize, Serialize};

/// Which camera a pose stands: the actor's, which the loop takes as a recorded command, or a free camera's, which
/// presentation takes at once and the loop never hears of, so it is taken while the game is paused and during a
/// replay.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GamePoseCamera {
  /// The actor's camera, a walking actor moved with it.
  #[default]
  Actor,
  /// A free camera, its flight started where none flies, the actor standing where it was.
  Free,
}
