use serde::Serialize;
use xrf_game_definition::Definition;

use crate::config::least_first_clamp::clamp_least_first;
use crate::definition::armor_piercing_bands::ArmorPiercingBands;
use crate::definition::armor_plate::ArmorPlate;

/// How armour meets bullets: by the plate over the bone struck.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ArmorBullets {
  /// The share of its power a bullet keeps at least, and all it keeps where the armour stops it.
  #[field(min = 0, max = 1)]
  pub hit_fraction: f32,
  /// How much more piercing than the armour a bullet needs to keep its power whole.
  #[field(default = 1.0, above = 0)]
  pub piercing_scale: f32,
  /// The armour of every bone no plate covers. A bone with none lets a bullet through whole.
  #[field(default = 0.0, min = 0)]
  pub default_armor: f32,
  /// The plates, each over bones of its own.
  pub plates: Vec<ArmorPlate>,
  /// Weighs bullets by bands of piercing instead.
  pub piercing_bands: Option<ArmorPiercingBands>,
}

impl ArmorBullets {
  /// Returns the armour over `bone`: its plate's, else the default, which a hit on no bone takes too.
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

  /// Returns every bone a plate covers with its armour, plate by plate.
  pub fn list_bones(&self) -> impl Iterator<Item = (&str, f32)> {
    self
      .plates
      .iter()
      .flat_map(|plate| plate.bones.iter().map(|bone| (bone.as_str(), plate.armor)))
  }

  /// Returns the share of its power a bullet of `armor_piercing` keeps against `armor`, already weighed by condition.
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
