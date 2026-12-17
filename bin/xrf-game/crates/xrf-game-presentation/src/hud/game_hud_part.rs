use serde::{Deserialize, Serialize};

/// A part of the HUD the player can hide on its own, taken by `hud` by the name serde reads it by, `get_name`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameHudPart {
  /// The condition's bars and effects, the quick slots and the weapon's readout.
  Indicators,
  /// The crosshair of the firearm in hand.
  Crosshair,
  /// The first-person hands and the weapon in them.
  Weapon,
}

impl GameHudPart {
  /// Every part in console order; adding one here lists it everywhere.
  pub const ALL: [Self; 3] = [Self::Indicators, Self::Crosshair, Self::Weapon];

  /// Returns the name `hud` takes and the status read writes.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Indicators => "indicators",
      Self::Crosshair => "crosshair",
      Self::Weapon => "weapon",
    }
  }

  /// Describes what it holds, as `hud` lists it.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Indicators => "the condition's bars and effects, the quick slots and the weapon's readout",
      Self::Crosshair => "the crosshair of the firearm in hand",
      Self::Weapon => "the first-person hands and the weapon in them",
    }
  }
}
