use serde::{Deserialize, Serialize};
use xrf_game_serialization::StateSerialize;

/// Side of a lean from cover, X-Ray's lookout (`mcLLookout`, `mcRLookout`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, StateSerialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum MovementLean {
  #[state(tag = 0)]
  Left,
  #[state(tag = 1)]
  Right,
}

impl MovementLean {
  /// Returns `-1` for the left and `1` for the right, the sign of the lean's roll.
  pub fn get_sign(self) -> f32 {
    match self {
      Self::Left => -1.0,
      Self::Right => 1.0,
    }
  }
}
