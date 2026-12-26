use serde::{Deserialize, Serialize};

/// Part of the HUD the player can hide. Its serde name, which `hud` takes, equals `get_name`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GameHudPart {
  /// Condition bars and effects, quick slots and the weapon's readout.
  Indicators,
  /// Crosshair of the firearm in hand.
  Crosshair,
  /// First-person hands and their weapon.
  Weapon,
}

impl GameHudPart {
  /// Every part, in console order.
  pub const ALL: [Self; 3] = [Self::Indicators, Self::Crosshair, Self::Weapon];

  /// Returns the name `hud` takes and the status read reports.
  pub fn get_name(self) -> &'static str {
    match self {
      Self::Indicators => "indicators",
      Self::Crosshair => "crosshair",
      Self::Weapon => "weapon",
    }
  }

  /// Returns the description `hud` lists the part with.
  pub(crate) fn describe(self) -> &'static str {
    match self {
      Self::Indicators => "the condition's bars and effects, the quick slots and the weapon's readout",
      Self::Crosshair => "the crosshair of the firearm in hand",
      Self::Weapon => "the first-person hands and the weapon in them",
    }
  }
}
