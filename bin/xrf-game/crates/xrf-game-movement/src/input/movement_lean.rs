use serde::{Deserialize, Serialize};
use xrf_game_objects::{StateDigest, StateHasher};

/// Side the player leans to from cover, X-Ray's lookout (`mcLLookout`, `mcRLookout`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MovementLean {
  Left,
  Right,
}

impl MovementLean {
  /// Returns `-1` to the left and `1` to the right, the sign of a lean's roll.
  pub fn get_sign(self) -> f32 {
    match self {
      Self::Left => -1.0,
      Self::Right => 1.0,
    }
  }
}

impl StateDigest for MovementLean {
  fn digest(&self, hasher: &mut StateHasher) {
    hasher.write_tag(match self {
      Self::Left => 0,
      Self::Right => 1,
    });
  }
}
