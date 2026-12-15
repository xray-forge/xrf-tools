use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// Player movement mode; [`crate::MovementModes`] holds how each moves.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, Archived)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum MovementMode {
  /// Free camera through everything.
  #[archived(tag = 0)]
  Fly,
  /// On foot, in the physics world.
  #[archived(tag = 1)]
  #[default]
  Walk,
}

impl MovementMode {
  /// Returns the other mode, as the noclip toggle does.
  pub fn toggled(self) -> Self {
    match self {
      Self::Fly => Self::Walk,
      Self::Walk => Self::Fly,
    }
  }
}
