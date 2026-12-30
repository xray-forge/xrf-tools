use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_health::HitImmunities;

use crate::creature::creature_sections::CreatureSections;
use crate::damage::hit_type::HitType;
use crate::import::config_section::ConfigSection;

/// Import of an `immunities_sect`, the factor on each hit type, read as `CHitImmunity::LoadImmunities` does.
pub(crate) struct HitImmunitiesImport;

impl HitImmunitiesImport {
  /// Reads the immunities section `name`. A type taken whole is left out.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str) -> WrittenDefinition {
    let mut immunities: DefinitionWriter = DefinitionWriter::new::<HitImmunities>();

    let Some(section) = sections.get(name) else {
      sections.note_section(name, "is missing, so creatures naming it take every hit whole");

      return immunities.finish();
    };

    immunities.start_part("factors");

    for (damage_type, factor) in Self::read_factors(sections, name, section) {
      if factor != 1.0 {
        immunities.write(damage_type, factor);
      }
    }

    immunities.finish()
  }

  /// Reads the factor on each hit type from `section`, the immunities section `name`, by the name of its damage type.
  pub(crate) fn read_factors(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
  ) -> [(&'static str, f32); HitType::ALL.len()] {
    HitType::ALL.map(|HitType { key, damage_type }| {
      (
        damage_type,
        sections.require(name, section, &format!("{key}_immunity"), 1.0),
      )
    })
  }
}
