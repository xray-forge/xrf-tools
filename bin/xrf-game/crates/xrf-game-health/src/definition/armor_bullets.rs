use serde::Serialize;
use xrf_game_definition::Definition;

use crate::config::least_first_clamp::clamp_least_first;
use crate::definition::armor_piercing_bands::ArmorPiercingBands;
use crate::definition::armor_plate::ArmorPlate;

/// Armour against bullets, which are the hits of every damage type whose armour is `plates`, by the plate over the bone
/// struck.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ArmorBullets {
  /// Least share of its power that a bullet keeps, and the share it keeps when the armour stops it.
  #[field(min = 0, max = 1)]
  pub hit_fraction: f32,
  /// Factor on the piercing a bullet needs beyond the armour to keep its whole power.
  #[field(default = 1.0, above = 0)]
  pub piercing_scale: f32,
  /// Armour of every bone without a plate. A bone with no armour lets a bullet through whole.
  #[field(default = 0.0, min = 0)]
  pub default_armor: f32,
  /// Plates over separate bones.
  pub plates: Vec<ArmorPlate>,
  /// Bands of piercing that weigh bullets instead.
  pub piercing_bands: Option<ArmorPiercingBands>,
}

impl ArmorBullets {
  /// Returns the armour over `bone`. A bone without a plate, and a hit on no bone, use the default.
  pub fn get_armor(&self, bone: Option<&str>) -> f32 {
    bone
      .and_then(|bone| {
        self
          .plates
          .iter()
          .find(|plate| plate.bones.iter().any(|covered| covered.eq_ignore_ascii_case(bone)))
      })
      .map_or(self.default_armor, |plate| plate.armor)
  }

  /// Returns every bone under a plate with its armour, plate by plate.
  pub fn list_bones(&self) -> impl Iterator<Item = (&str, f32)> {
    self
      .plates
      .iter()
      .flat_map(|plate| plate.bones.iter().map(|bone| (bone.as_str(), plate.armor)))
  }

  /// Returns the share of its power that a bullet of `armor_piercing` keeps against `armor`, which the item's condition
  /// has already weakened.
  pub(crate) fn get_kept_share(&self, armor: f32, armor_piercing: f32) -> f32 {
    match self.piercing_bands {
      Some(ArmorPiercingBands { margin, stopped_factor }) if armor_piercing <= armor / margin => {
        if armor_piercing <= armor * margin {
          self.hit_fraction * stopped_factor
        } else {
          self.hit_fraction
        }
      }
      Some(ArmorPiercingBands { margin, stopped_factor }) => {
        let mut share: f32 = (armor_piercing - armor * margin) / (armor_piercing * (1.1 - armor * stopped_factor));

        if armor_piercing / 2.0 > armor / margin {
          share /= stopped_factor;
        }

        clamp_least_first(share, self.hit_fraction, 1.0)
      }
      None if armor_piercing <= armor => self.hit_fraction,
      None => clamp_least_first(
        (armor_piercing - armor) / (armor_piercing * self.piercing_scale),
        self.hit_fraction,
        1.0,
      ),
    }
  }
}
