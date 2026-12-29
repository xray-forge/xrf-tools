use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_health::HitImmunities;

use crate::creature::creature_sections::CreatureSections;
use crate::import::config_section::ConfigSection;

/// Import of an `immunities_sect`, the factor on each kind of hit, read as `CHitImmunity::LoadImmunities` does.
pub(crate) struct HitImmunitiesImport;

impl HitImmunitiesImport {
  /// Hit kinds that immunities name.
  const HITS: [&'static str; 9] = [
    "burn",
    "shock",
    "chemical_burn",
    "radiation",
    "telepatic",
    "wound",
    "fire_wound",
    "strike",
    "explosion",
  ];

  /// Reads the immunities section `name`.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str) -> WrittenDefinition {
    let mut immunities: DefinitionWriter = DefinitionWriter::new::<HitImmunities>();

    let Some(section) = sections.get(name) else {
      sections.note_section(name, "is missing, so creatures naming it take every hit whole");

      return immunities.finish();
    };

    for (hit, factor) in Self::read_factors(sections, name, section) {
      immunities.write(hit, factor);
    }

    immunities.finish()
  }

  /// Reads the factor on each kind of hit from `section`, the immunities section `name`.
  pub(crate) fn read_factors(
    sections: &mut CreatureSections<'_>,
    name: &str,
    section: ConfigSection<'_>,
  ) -> [(&'static str, f32); Self::HITS.len()] {
    Self::HITS.map(|hit| (hit, sections.require(name, section, &format!("{hit}_immunity"), 1.0)))
  }
}
