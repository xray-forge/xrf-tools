use xrf_collections::{BTreeMap, BTreeSet};
use xrf_game_config::{ConfigFile, SectionNames};
use xrf_game_death::{LootCountsDefinition, LootCountsDefinitions};
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_ltx::Section;

use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::definition_text::DefinitionText;
use crate::import::object_sections::ObjectSections;

/// Import of the counts of what the dead drop, a section of `managers\drop_manager.ltx` for each difficulty.
pub(crate) struct LootCountsImport<'a> {
  pub(crate) items: &'a ObjectSections<'a>,
  pub(crate) notes: &'a mut Vec<DefinitionImportNote>,
}

impl LootCountsImport<'_> {
  /// File for loot counts, under a tree's `definitions`.
  const PATH: &'static str = "items/loot_counts.ltx";

  /// Section of the counts that the others are compared with: those of the difficulty `stalker`, which a game that
  /// chooses none is played at.
  const DEFAULT_SECTION: &'static str = "item_count_1";

  /// Section of each other difficulty, with its name.
  const SECTIONS: [(&'static str, &'static str); 3] = [
    ("item_count_0", "novice"),
    ("item_count_2", "veteran"),
    ("item_count_3", "master"),
  ];

  /// Writes the counts of `drops`, those of a difficulty but the default one only where they differ from it. An item
  /// that the default one counts and another does not, for want of its section too, is counted 0 there.
  ///
  /// Returns the file with the names of the counts written.
  pub(crate) fn read_all(mut self, drops: &ConfigFile) -> (DefinitionText, BTreeSet<&'static str>) {
    let mut text: DefinitionText = DefinitionText::new(Self::PATH);
    let mut names: BTreeSet<&'static str> = BTreeSet::new();
    let mut unknown: BTreeSet<String> = BTreeSet::new();
    let mut read = |section: &str| -> BTreeMap<String, (u16, u16)> {
      let Some(counts) = drops.get_ltx().section(section) else {
        self.notes.push(DefinitionImportNote::of_section(
          section,
          "is missing, so none drop at its difficulty",
        ));

        return BTreeMap::new();
      };

      self.read_section(section, counts, &mut unknown)
    };
    let default: BTreeMap<String, (u16, u16)> = read(Self::DEFAULT_SECTION);

    if !default.is_empty() {
      text.push(LootCountsDefinitions::DEFAULT, &Self::write(&default));
      names.insert(LootCountsDefinitions::DEFAULT);
    }

    for (section, name) in Self::SECTIONS {
      let mut counts: BTreeMap<String, (u16, u16)> = read(section);

      for item in default.keys() {
        counts.entry(item.clone()).or_insert((0, 0));
      }

      counts.retain(|item, bounds| default.get(item) != Some(bounds));

      if !counts.is_empty() {
        text.push(name, &Self::write(&counts));
        names.insert(name);
      }
    }

    (text, names)
  }

  /// Returns the least and the greatest count of each item of `counts`, by the item's name. What does not read is noted
  /// and left out, and so is what is no item, once for all sections by `unknown`.
  fn read_section(
    &mut self,
    section: &str,
    counts: &Section,
    unknown: &mut BTreeSet<String>,
  ) -> BTreeMap<String, (u16, u16)> {
    let mut read: BTreeMap<String, (u16, u16)> = BTreeMap::new();

    for (key, text) in counts {
      if self.items.find(key).is_none() {
        if unknown.insert(String::from(key)) {
          self.notes.push(DefinitionImportNote::of_key(
            section,
            key,
            "is no item, so it is not counted",
          ));
        }

        continue;
      }

      let bounds: Option<Vec<u16>> = text.split(',').map(Self::read_bound).collect();

      match bounds.as_deref() {
        Some([min]) => {
          read.insert(SectionNames::get_name(key).into_owned(), (*min, *min));
        }
        Some([min, max]) => {
          read.insert(SectionNames::get_name(key).into_owned(), (*min, *max));
        }
        _ => self.notes.push(DefinitionImportNote::of_key(
          section,
          key,
          format!("'{text}' is neither one whole number nor two, so none drop"),
        )),
      }
    }

    read
  }

  /// Returns the whole number that `text` writes, `2.0` as 2.
  fn read_bound(text: &str) -> Option<u16> {
    let bound: f32 = text.trim().parse().ok()?;

    (bound.fract() == 0.0 && (0.0..=f32::from(u16::MAX)).contains(&bound)).then_some(bound as u16)
  }

  fn write(counts: &BTreeMap<String, (u16, u16)>) -> WrittenDefinition {
    let mut definition: DefinitionWriter = DefinitionWriter::new::<LootCountsDefinition>();

    for (item, (min, max)) in counts {
      definition.write(&format!("counts.{item}.min"), min);

      if max != min {
        definition.write(&format!("counts.{item}.max"), max);
      }
    }

    definition.finish()
  }
}
