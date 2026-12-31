use xrf_game_ballistics::ExplosionDefinition;
use xrf_game_definition::DefinitionWriter;

use crate::damage::hit_type::HitType;
use crate::entity::entity_section::EntitySection;
use crate::entity::entity_sections::EntitySections;
use crate::entity::imported_references::ImportedReferences;
use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;

/// Import of the explosion of each section that has one (`CExplosive::Load`).
pub(crate) struct ExplosionImport;

impl ExplosionImport {
  /// File for explosions, under a tree's `definitions`.
  const PATH: &'static str = "weapons/explosions.ltx";

  const RADIUS_KEY: &'static str = "blast_r";

  const BLAST_TYPE_KEY: &'static str = "hit_type_blast";

  const COUNT_KEY: &'static str = "frags";

  const FRAGMENT_TYPE_KEY: &'static str = "hit_type_frag";

  /// Field of each number of a blast and the key it is read from, all of which X-Ray requires.
  const BLAST_NUMBERS: [(&'static str, &'static str); 3] = [
    ("power", "blast"),
    ("impulse", "blast_impulse"),
    ("up_throw", "up_throw_factor"),
  ];

  /// Field of each number of the fragments and the key it is read from, all of which X-Ray requires. Without the first
  /// two, no fragment flies.
  const FRAGMENT_NUMBERS: [(&'static str, &'static str); 4] = [
    ("speed", "fragment_speed"),
    ("range", "frags_r"),
    ("power", "frag_hit"),
    ("impulse", "frag_hit_impulse"),
  ];

  /// Piercing of a fragment, which `CExplosive::Explode` gives in code.
  const FRAGMENT_PIERCING: f32 = 1.0;

  /// Keys of an explosion, which the import of items counts as read.
  pub(crate) const KEYS: [&'static str; 11] = [
    Self::RADIUS_KEY,
    Self::BLAST_TYPE_KEY,
    Self::COUNT_KEY,
    Self::FRAGMENT_TYPE_KEY,
    Self::BLAST_NUMBERS[0].1,
    Self::BLAST_NUMBERS[1].1,
    Self::BLAST_NUMBERS[2].1,
    Self::FRAGMENT_NUMBERS[0].1,
    Self::FRAGMENT_NUMBERS[1].1,
    Self::FRAGMENT_NUMBERS[2].1,
    Self::FRAGMENT_NUMBERS[3].1,
  ];

  /// Reads the explosion of each of `sections` that has a blast or fragments, unlike a smoke grenade, and adds it to
  /// `references`.
  ///
  /// A part without a hit type that X-Ray knows is left out and noted, and a missing number is noted.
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
      let mut explosion: DefinitionWriter = DefinitionWriter::new::<ExplosionDefinition>();
      let has_blast: bool = Self::write_blast(section, &mut explosion, notes);
      let has_fragments: bool = Self::write_fragments(section, &mut explosion, notes);

      if has_blast || has_fragments {
        references.add(definition_name, "explosion", definition_name);
        text.push(definition_name, &explosion.finish());
      }
    }

    text
  }

  /// Writes the blast of `section`, one with a radius above 0, and returns whether it has any.
  fn write_blast(
    section: ConfigSection<'_>,
    explosion: &mut DefinitionWriter,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> bool {
    let Some(radius) = section.get_f32(Self::RADIUS_KEY).filter(|radius| *radius > 0.0) else {
      return false;
    };
    let Some(damage_type) = Self::read_damage_type(section, Self::BLAST_TYPE_KEY, "blast", notes) else {
      return false;
    };

    explosion.start_part("blast");
    explosion.write("radius", radius);
    Self::write_numbers(section, &Self::BLAST_NUMBERS, explosion, notes);
    explosion.write("damage_type", damage_type);

    true
  }

  /// Writes the fragments of `section`, those of a count, speed and range above 0, and returns whether it has any.
  fn write_fragments(
    section: ConfigSection<'_>,
    explosion: &mut DefinitionWriter,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> bool {
    let Some(count) = section.get_f32(Self::COUNT_KEY).filter(|count| *count >= 1.0) else {
      return false;
    };

    for (_, key) in &Self::FRAGMENT_NUMBERS[..2] {
      if section.get_f32(key).is_none_or(|number| number <= 0.0) {
        notes.push(DefinitionImportNote::of_key(
          section.get_name(),
          key,
          "is not above 0, so it throws no fragments",
        ));

        return false;
      }
    }

    let Some(damage_type) = Self::read_damage_type(section, Self::FRAGMENT_TYPE_KEY, "fragments", notes) else {
      return false;
    };

    explosion.start_part("fragments");
    explosion.write("count", count.trunc());
    Self::write_numbers(section, &Self::FRAGMENT_NUMBERS, explosion, notes);
    explosion.write("armor_piercing", Self::FRAGMENT_PIERCING);
    explosion.write("damage_type", damage_type);

    true
  }

  /// Writes the field of each of `numbers`. A missing one is noted and written as 0.
  fn write_numbers(
    section: ConfigSection<'_>,
    numbers: &[(&str, &str)],
    explosion: &mut DefinitionWriter,
    notes: &mut Vec<DefinitionImportNote>,
  ) {
    for (field, key) in numbers {
      let number: f32 = section.get_f32(key).unwrap_or_else(|| {
        notes.push(DefinitionImportNote::of_key(
          section.get_name(),
          key,
          "is missing, so it is written as 0",
        ));

        0.0
      });

      explosion.write(field, number);
    }
  }

  /// Returns the damage type of the hit type at `key`; `None` without one that X-Ray knows, noted as leaving the
  /// explosion without its `part`.
  fn read_damage_type(
    section: ConfigSection<'_>,
    key: &str,
    part: &str,
    notes: &mut Vec<DefinitionImportNote>,
  ) -> Option<&'static str> {
    let hit_type: Option<&str> = section.get(key);
    let found: Option<HitType> = hit_type.and_then(|name| HitType::find(name.trim()));

    if found.is_none() {
      let problem: &str = if hit_type.is_some() {
        "is no hit type"
      } else {
        "is missing"
      };

      notes.push(DefinitionImportNote::of_key(
        section.get_name(),
        key,
        format!("{problem}, so its explosion has no {part}"),
      ));
    }

    found.map(|hit_type| hit_type.damage_type)
  }
}
