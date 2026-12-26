use xrf_collections::HashMap;
use xrf_game_config::ConfigReader;

use crate::config::least_first_clamp::clamp_least_first;

/// Armour of a stalker's bones against bullets, X-Ray's `SBoneProtections`, from the `bones_protection_sect` of its
/// visual. Bones the section does not name use its `default` line.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneProtections {
  default_armor: f32,
  /// Armour by bone name, in lower case as X-Ray names bones.
  armors: HashMap<String, f32>,
  /// Least share of its power that a bullet keeps, and the share it keeps when the armour stops it
  /// (`hit_fraction_npc`).
  pub hit_fraction: f32,
  /// Factor on the piercing a bullet needs beyond the armour to keep its power (`ap_scale`).
  pub ap_scale: f32,
}

impl Default for BoneProtections {
  /// Creates protections without armour. A stopped bullet keeps 0.1 of its power, as in `SBoneProtections::reload`.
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
  /// Line for every bone the section does not name.
  const DEFAULT_KEY: &'static str = "default";

  const HIT_FRACTION_KEY: &'static str = "hit_fraction_npc";

  const AP_SCALE_KEY: &'static str = "ap_scale";

  /// Reads a bone protection section as X-Ray's `SBoneProtections::reload` does.
  ///
  /// `hit_fraction_npc` and `ap_scale` are optional. Every other key, except another hit fraction, is a bone with a
  /// `factor, armor[, passes_bullet]` line. Numbers are read as C's `atof` does.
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

  /// Returns the armour on `bone` (`getBoneArmor`). A bone the section does not name, and a hit on no bone, use the
  /// default.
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

  /// Returns the power that a bullet of `power` and `armor_piercing` strikes `bone` with (`CAI_Stalker::Hit`).
  ///
  /// A bone without armour takes the whole power. A bullet that pierces the armour keeps its excess piercing divided by
  /// its piercing and by the AP scale, from the hit fraction up to 1. A stopped bullet keeps the hit fraction.
  pub fn take(&self, power: f32, armor_piercing: f32, bone: Option<&str>) -> f32 {
    let armor: f32 = self.get_armor(bone);

    // X-Ray's `fis_zero` compares with `EPS`, 1e-7.
    if armor.abs() < 1e-7 {
      power
    } else if armor_piercing > armor {
      let share: f32 = (armor_piercing - armor) / (armor_piercing * self.ap_scale);

      // A hit fraction above 1 wins over the upper limit.
      power * clamp_least_first(share, self.hit_fraction, 1.0)
    } else {
      power * self.hit_fraction
    }
  }

  /// Returns the armour of a bone line, its second number, read as C's `atof` does. A missing or unreadable number is
  /// 0.
  fn parse_armor(value: &str) -> f32 {
    value
      .split(',')
      .nth(1)
      .map_or(0.0, |item| item.trim().parse::<f32>().unwrap_or(0.0))
  }
}
