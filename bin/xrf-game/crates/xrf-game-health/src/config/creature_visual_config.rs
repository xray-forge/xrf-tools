use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::config::bone_protections::BoneProtections;
use crate::definition::damage_type_values::DamageTypeValues;
use crate::definition::hit_immunities::HitImmunities;

/// Immunities and bone armour that a stalker's visual gives through its user data, as X-Ray's `CAI_Stalker::reload`
/// reads them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatureVisualConfig {
  /// Immunities from the `immunities_sect` of `[immunities]`. `None` keeps those of the creature's section.
  pub immunities: Option<Arc<HitImmunities>>,
  /// Bone armour from the `bones_protection_sect` of `[bone_protection]`. `None` gives no armour.
  pub protections: Option<Arc<BoneProtections>>,
}

impl CreatureVisualConfig {
  const IMMUNITIES_SECTION: &'static str = "immunities";

  const IMMUNITIES_KEY: &'static str = "immunities_sect";

  const PROTECTION_SECTION: &'static str = "bone_protection";

  const PROTECTION_KEY: &'static str = "bones_protection_sect";

  /// Keys of an immunities section, each with the name of its damage type.
  const IMMUNITIES: [(&'static str, &'static str); 9] = [
    ("burn_immunity", "burn"),
    ("shock_immunity", "shock"),
    ("chemical_burn_immunity", "chemical"),
    ("radiation_immunity", "radiation"),
    ("telepatic_immunity", "psychic"),
    ("wound_immunity", "cut"),
    ("fire_wound_immunity", "bullet"),
    ("strike_immunity", "impact"),
    ("explosion_immunity", "explosion"),
  ];

  /// Reads the `user_data` of a visual, and the sections it names from `system` (`CAI_Stalker::reload`).
  ///
  /// An `[immunities]` section requires its `immunities_sect`. A `bones_protection_sect` is optional. Anything missing
  /// adds an issue.
  pub fn read(system: &ConfigFile, user_data: &ConfigFile, issues: &mut ConfigIssues) -> Self {
    let immunity_section: Option<String> = user_data
      .read_section(Self::IMMUNITIES_SECTION, issues)
      .and_then(|mut section| Self::require_name(&mut section, Self::IMMUNITIES_KEY));
    let protection_section: Option<String> =
      user_data
        .read_section(Self::PROTECTION_SECTION, issues)
        .and_then(|section| {
          section
            .get_text(Self::PROTECTION_KEY)
            .map(|name| String::from(name.trim()))
        });

    Self {
      immunities: immunity_section.and_then(|name| {
        system
          .require_section(&name, issues)
          .map(|mut section| Arc::new(Self::read_immunities(&mut section)))
      }),
      protections: protection_section.and_then(|name| {
        system
          .require_section(&name, issues)
          .map(|mut section| Arc::new(BoneProtections::read(&mut section)))
      }),
    }
  }

  /// Returns whether the visual changes nothing for its creatures.
  pub fn is_empty(&self) -> bool {
    self.immunities.is_none() && self.protections.is_none()
  }

  /// Reads an immunities section as X-Ray's `CHitImmunity::LoadImmunities`. Every key is required, and a missing one
  /// takes its damage type in full.
  fn read_immunities(section: &mut ConfigReader<'_, '_>) -> HitImmunities {
    let factors: BTreeMap<String, f32> = Self::IMMUNITIES
      .into_iter()
      .map(|(key, damage_type)| (String::from(damage_type), section.require_or(key, 1.0)))
      .collect();

    HitImmunities {
      factors: DamageTypeValues::from(factors),
    }
  }

  /// Returns the section name under `key` of `section`, and adds an issue when it is missing.
  fn require_name(section: &mut ConfigReader<'_, '_>, key: &str) -> Option<String> {
    let name: Option<String> = section.get_text(key).map(|name| String::from(name.trim()));

    if name.is_none() {
      section.push_key(key, "is missing");
    }

    name
  }
}
