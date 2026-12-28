use serde::{Deserialize, Serialize};
use xrf_game_serialization::StateSerialize;

/// Way a creature moves. [`crate::MovementModes`] holds the settings of flying and walking.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize, StateSerialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum MovementMode {
  /// Free camera that passes through everything.
  #[state(tag = 0)]
  Fly,
  /// Walking by keys in the physics world.
  #[state(tag = 1)]
  #[default]
  Walk,
  /// Walking on the level's navigation mesh, outside the physics world. No game starts its player in this mode.
  #[state(tag = 2)]
  #[serde(skip)]
  NavWalk,
  /// Falling through the physics world after a launch off the mesh, until the landing. No game starts its player in
  /// this mode, as walking falls by itself.
  #[state(tag = 3)]
  #[serde(skip)]
  Falling,
  /// Knocked down or dead. The body follows its `Knockdown` row, not its controller. No game starts its player in this
  /// mode.
  #[state(tag = 4)]
  #[serde(skip)]
  Down,
}

impl MovementMode {
  /// Returns the mode after the noclip toggle: walking from flight, and flight from any other.
  pub fn toggled(self) -> Self {
    match self {
      Self::Fly => Self::Walk,
      Self::Walk | Self::NavWalk | Self::Falling | Self::Down => Self::Fly,
    }
  }
}
