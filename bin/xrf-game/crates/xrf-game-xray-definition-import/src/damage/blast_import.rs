use xrf_game_ballistics::BlastDefinition;
use xrf_game_definition::DefinitionWriter;

use crate::damage::hit_type::HitType;
use crate::entity::entity_section::EntitySection;
use crate::entity::entity_sections::EntitySections;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Import of the blast of each section that explodes (`CExplosive::Load`).
pub(crate) struct BlastImport;

impl BlastImport {
  /// File for blasts, under a tree's `definitions`.
  const PATH: &'static str = "weapons/blasts.ltx";

  const RADIUS_KEY: &'static str = "blast_r";

  const HIT_TYPE_KEY: &'static str = "hit_type_blast";

  /// Field of each number and the key it is read from, all of which X-Ray requires.
  const NUMBERS: [(&'static str, &'static str); 3] = [
    ("power", "blast"),
    ("impulse", "blast_impulse"),
    ("up_throw", "up_throw_factor"),
  ];

  /// Keys of a blast, which the import of items counts as read.
  pub(crate) const KEYS: [&'static str; 5] = [
    Self::RADIUS_KEY,
    Self::HIT_TYPE_KEY,
    Self::NUMBERS[0].1,
    Self::NUMBERS[1].1,
    Self::NUMBERS[2].1,
  ];

  /// Reads the blast of each of `sections` that has a radius above 0, unlike a smoke grenade, and adds it to
  /// `references`. One without a hit type that X-Ray knows is left out and noted, and a missing number is noted.
  pub(crate) fn read_all(
    config: &ConfigReader<'_>,
    sections: &EntitySections<'_>,
    references: &mut ImportedReferences,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> DefinitionText {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);

    for EntitySection {
      name,
      definition_name,
      section,
      class: _,
    } in sections.iter()
    {
      // The section is not opened, so what else a prop's says is not noted.
      let section: ConfigSection<'_> = ConfigSection::new(config, name, section);
      let Some(radius) = section.get_f32(Self::RADIUS_KEY).filter(|radius| *radius > 0.0) else {
        continue;
      };
      let hit_type: Option<&str> = section.get(Self::HIT_TYPE_KEY);
      let Some(HitType { damage_type, .. }) = hit_type.and_then(|key| HitType::find(key.trim())) else {
        let problem: &str = if hit_type.is_some() {
          "is no hit type"
        } else {
          "is missing"
        };

        notes.push(DefinitionImportNote::of_key(
          name,
          Self::HIT_TYPE_KEY,
          format!("{problem}, so it does not explode"),
        ));

        continue;
      };
      let mut blast: DefinitionWriter = DefinitionWriter::new::<BlastDefinition>();

      blast.write("radius", radius);

      for (field, key) in Self::NUMBERS {
        let number: f32 = section.get_f32(key).unwrap_or_else(|| {
          notes.push(DefinitionImportNote::of_key(
            name,
            key,
            "is missing, so it is written as 0",
          ));

          0.0
        });

        blast.write(field, number);
      }

      blast.write("damage_type", damage_type);
      references.add(definition_name, "blast", definition_name);
      text.push(definition_name, &blast.finish());
    }

    text
  }
}
