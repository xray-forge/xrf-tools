use serde::{Deserialize, Serialize};
use xrf_game_archive::Archived;

/// How a creature moves; [`crate::MovementModes`] holds the settings of those moved by keys.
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
  /// On foot, on the level's AI map, never in the physics world. No game starts its player so.
  #[archived(tag = 2)]
  #[serde(skip)]
  NavWalk,
  /// In the air through the physics world, launched off the AI map until it lands. No game starts its player so, whose
  /// walk falls by itself.
  #[archived(tag = 3)]
  #[serde(skip)]
  Falling,
  /// Knocked down or dead: its body falls, lies or gets up as its `Knockdown` row has it, whatever its controller asks.
  /// No game starts its player so.
  #[archived(tag = 4)]
  #[serde(skip)]
  Down,
}

impl MovementMode {
  /// Returns the mode the noclip toggle leads to: flight from any other, and back from it on foot.
  pub fn toggled(self) -> Self {
    match self {
      Self::Fly => Self::Walk,
      Self::Walk | Self::NavWalk | Self::Falling | Self::Down => Self::Fly,
    }
  }
}
