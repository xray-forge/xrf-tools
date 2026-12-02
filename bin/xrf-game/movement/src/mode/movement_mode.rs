use serde::{Deserialize, Serialize};
use xrf_game_objects::{StateDigest, StateHasher};

/// Player movement mode; [`crate::MovementModes`] holds how each moves.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementMode {
  /// Free camera through everything.
  #[default]
  Fly,
  /// On foot, in the physics world.
  Walk,
}

impl StateDigest for MovementMode {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Fly => 0,
      Self::Walk => 1,
    });
  }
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
