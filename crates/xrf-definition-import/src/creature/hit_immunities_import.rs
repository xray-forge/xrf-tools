use crate::creature::creature_sections::CreatureSections;
use crate::creature::shared_definition::SharedDefinition;

/// What an `immunities_sect` multiplies each kind of hit by, as `CHitImmunity::LoadImmunities` reads it.
pub(crate) struct HitImmunitiesImport;

impl HitImmunitiesImport {
  pub(crate) const KIND: &'static str = "hit_immunities";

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

  /// Reads the immunities section `name`, a kind of hit taken whole left out.
  pub(crate) fn read(sections: &mut CreatureSections<'_>, name: &str) -> SharedDefinition {
    let mut immunities: SharedDefinition = SharedDefinition::default();

    let Some(section) = sections.get(name) else {
      sections.note_section(name, "is missing, so creatures naming it take every hit whole");

      return immunities;
    };

    for hit in Self::HITS {
      let factor: f32 = sections.require(name, section, &format!("{hit}_immunity"), 1.0);

      immunities.push_unless("", hit, factor, &1.0);
    }

    immunities
  }
}
