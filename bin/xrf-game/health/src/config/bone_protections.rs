use std::collections::HashMap;

use xrf_game_config::ConfigReader;

/// A stalker's armour on each bone against bullets, `SBoneProtections` as its visual's `bones_protection_sect` gives
/// it: every bone at the `default` line's armour, the bones the section names at their own, and how much of a bullet
/// the armour lets through.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneProtections {
  default_armor: f32,
  /// By bone name in lower case, as X-Ray names bones.
  armors: HashMap<String, f32>,
  /// The share of its power a bullet keeps at least, and all it keeps when the armour stops it (`hit_fraction_npc`).
  pub hit_fraction: f32,
  /// How much more piercing a bullet needs past the armour to keep its power (`ap_scale`).
  pub ap_scale: f32,
}

impl Default for BoneProtections {
  /// No armour, a stopped bullet keeping a tenth, as `SBoneProtections::reload` starts.
  fn default() -> Self {
    Self {
      default_armor: 0.0,
      armors: HashMap::new(),
      hit_fraction: 0.1,
      ap_scale: 1.0,
    }
  }
}

impl BoneProtections {
  /// The line every bone the section does not name takes.
  const DEFAULT_KEY: &'static str = "default";

  const HIT_FRACTION_KEY: &'static str = "hit_fraction_npc";

  const AP_SCALE_KEY: &'static str = "ap_scale";

  /// Reads a bone protection section as `SBoneProtections::reload` does: `hit_fraction_npc` and `ap_scale` optional,
  /// every other key but a hit fraction's a bone's `factor, armor[, passes_bullet]` line, each number as `atof` reads
  /// it.
  pub fn read(section: &mut ConfigReader<'_, '_>) -> Self {
    let fallback: Self = Self::default();
    let mut protections: Self = Self {
      hit_fraction: section.read_or(Self::HIT_FRACTION_KEY, fallback.hit_fraction),
      ap_scale: section.read_or(Self::AP_SCALE_KEY, fallback.ap_scale),
      ..fallback
    };

    for key in section.get_keys() {
      if key.contains("hit_fraction") || key == Self::AP_SCALE_KEY {
        continue;
      }

      let armor: f32 = section.get_text(key).map_or(0.0, Self::parse_armor);

      if key == Self::DEFAULT_KEY {
        protections.default_armor = armor;
      } else {
        protections.armors.insert(key.to_ascii_lowercase(), armor);
      }
    }

    protections
  }

  /// Returns the armour on `bone` (`getBoneArmor`): its own, else the default's, which a hit on no bone takes too.
  pub fn get_armor(&self, bone: Option<&str>) -> f32 {
    bone
      .and_then(|bone| self.armors.get(&bone.to_ascii_lowercase()))
      .copied()
      .unwrap_or(self.default_armor)
  }

  /// Returns the armour of every bone the section does not name.
  pub fn get_default_armor(&self) -> f32 {
    self.default_armor
  }

  /// Returns the bones the section names, in lower case, with their armour, ordered by name.
  pub fn get_armors(&self) -> Vec<(&str, f32)> {
    let mut armors: Vec<(&str, f32)> = self
      .armors
      .iter()
      .map(|(bone, armor)| (bone.as_str(), *armor))
      .collect();

    armors.sort_unstable_by(|left, right| left.0.cmp(right.0));

    armors
  }

  /// Returns the power a bullet of `power` and `armor_piercing` strikes `bone` with (`CAI_Stalker::Hit`): whole on a
  /// bone without armour; a piercing past the armour keeps the share it passes by over the AP scale, held between the
  /// hit fraction and whole; one that does not keeps the hit fraction alone.
  pub fn take(&self, (power, armor_piercing): (f32, f32), bone: Option<&str>) -> f32 {
    let armor: f32 = self.get_armor(bone);

    // `fis_zero` with `EPS`, X-Ray's 1e-7.
    if armor.abs() < 1e-7 {
      power
    } else if armor_piercing > armor {
      let share: f32 = (armor_piercing - armor) / (armor_piercing * self.ap_scale);

      // `clamp` as X-Ray writes it, the least tested first, so a fraction above 1 wins.
      power
        * if share < self.hit_fraction {
          self.hit_fraction
        } else {
          share.min(1.0)
        }
    } else {
      power * self.hit_fraction
    }
  }

  /// Reads a bone line's armour, its second number, as `atof` does: a missing or unreadable one is 0.
  fn parse_armor(value: &str) -> f32 {
    value
      .split(',')
      .nth(1)
      .map_or(0.0, |item| item.trim().parse::<f32>().unwrap_or(0.0))
  }
}
