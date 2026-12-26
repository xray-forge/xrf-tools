use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_health::HitImmunities;

use crate::creature::creature_sections::CreatureSections;

/// What an `immunities_sect` multiplies each kind of hit by, as `CHitImmunity::LoadImmunities` reads it.
pub(crate) struct HitImmunitiesImport;

impl HitImmunitiesImport {
  /// The kinds of hit immunities name.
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

    for hit in Self::HITS {
      let factor: f32 = sections.require(name, section, &format!("{hit}_immunity"), 1.0);

      immunities.write(hit, factor);
    }

    immunities.finish()
  }
}
