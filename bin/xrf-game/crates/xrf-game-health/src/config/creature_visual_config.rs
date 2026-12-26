use std::sync::Arc;

use xrf_game_config::{ConfigFile, ConfigIssues, ConfigReader};

use crate::config::bone_protections::BoneProtections;
use crate::definition::hit_immunities::HitImmunities;

/// What a stalker's visual gives its hits through its user data, as `CAI_Stalker::reload` reads it: immunities in place
/// of its section's, and its bones' armour against bullets.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatureVisualConfig {
  /// Its `[immunities]` `immunities_sect`'s; `None` keeps the section's.
  pub immunities: Option<Arc<HitImmunities>>,
  /// Its `[bone_protection]` `bones_protection_sect`'s; `None` for no armour.
  pub protections: Option<Arc<BoneProtections>>,
}

impl CreatureVisualConfig {
  const IMMUNITIES_SECTION: &'static str = "immunities";

  const IMMUNITIES_KEY: &'static str = "immunities_sect";

  const PROTECTION_SECTION: &'static str = "bone_protection";

  const PROTECTION_KEY: &'static str = "bones_protection_sect";

  /// Reads a visual's `user_data` as `CAI_Stalker::reload` does, the sections it names from `system`: an `[immunities]`
  /// section requires its `immunities_sect`, a `bones_protection_sect` is read only when present. What is missing is
  /// an issue in `issues`.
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

  /// Returns whether it changes nothing a creature's section gives.
  pub fn is_empty(&self) -> bool {
    self.immunities.is_none() && self.protections.is_none()
  }

  /// Reads an immunities section as `CHitImmunity::LoadImmunities` does, every key required, a missing one taking its
  /// kind of hit whole.
  fn read_immunities(section: &mut ConfigReader<'_, '_>) -> HitImmunities {
    HitImmunities {
      burn: section.require_or("burn_immunity", 1.0),
      shock: section.require_or("shock_immunity", 1.0),
      chemical_burn: section.require_or("chemical_burn_immunity", 1.0),
      radiation: section.require_or("radiation_immunity", 1.0),
      telepatic: section.require_or("telepatic_immunity", 1.0),
      wound: section.require_or("wound_immunity", 1.0),
      fire_wound: section.require_or("fire_wound_immunity", 1.0),
      strike: section.require_or("strike_immunity", 1.0),
      explosion: section.require_or("explosion_immunity", 1.0),
    }
  }

  /// Returns the section name `key` of `section` gives, an issue when it is missing.
  fn require_name(section: &mut ConfigReader<'_, '_>, key: &str) -> Option<String> {
    let name: Option<String> = section.get_text(key).map(|name| String::from(name.trim()));

    if name.is_none() {
      section.push_key(key, "is missing");
    }

    name
  }
}
