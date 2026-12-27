use xrf_collections::BTreeSet;

use crate::import::config_reader::ConfigReader;
use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;

/// Config sections that creatures are read from, with the notes on missing keys.
pub(crate) struct CreatureSections<'a> {
  config: &'a ConfigReader<'a>,
  notes: &'a mut Vec<DefinitionImportNote>,
  /// Section and key of each note, so a section shared by many creatures is noted once.
  noted: BTreeSet<(String, String)>,
}

impl<'a> CreatureSections<'a> {
  /// Creates a reader of `config` that adds its notes to `notes`.
  pub(crate) fn new(config: &'a ConfigReader<'a>, notes: &'a mut Vec<DefinitionImportNote>) -> Self {
    Self {
      config,
      notes,
      noted: BTreeSet::new(),
    }
  }

  pub(crate) fn get(&self, name: &str) -> Option<ConfigSection<'a>> {
    self.config.find(name)
  }

  /// Returns the section that `key` of creature section `name` names, noting a missing one with its `effect`.
  pub(crate) fn find_named(
    &mut self,
    name: &str,
    section: ConfigSection<'_>,
    key: &str,
    effect: &str,
  ) -> Option<ConfigSection<'a>> {
    let target: &str = section.get(key)?.trim();
    let found: Option<ConfigSection<'a>> = self.get(target);

    if found.is_none() {
      self.note(name, key, &format!("names [{target}], which is missing, so {effect}"));
    }

    found
  }

  /// Returns the number of `key` in `section`, named `name`, or `fallback` with a note. X-Ray requires the key.
  pub(crate) fn require(&mut self, name: &str, section: ConfigSection<'_>, key: &str, fallback: f32) -> f32 {
    section.get_f32(key).unwrap_or_else(|| {
      self.note(name, key, &format!("is missing, so it is written as {fallback}"));

      fallback
    })
  }

  /// Adds a note on `key` of section `name`, once for each key.
  pub(crate) fn note(&mut self, name: &str, key: &str, message: &str) {
    if self.noted.insert((String::from(name), String::from(key))) {
      self.notes.push(DefinitionImportNote::of_key(name, key, message));
    }
  }

  /// Adds a note on section `name` as a whole.
  pub(crate) fn note_section(&mut self, name: &str, message: &str) {
    self.notes.push(DefinitionImportNote::of_section(name, message));
  }
}
