use xrf_collections::BTreeSet;
use xrf_ltx::{Ltx, Section};

use crate::import::definition_import_note::DefinitionImportNote;

/// The config sections creatures are read from, with the notes on what they lack.
pub(crate) struct CreatureSections<'a> {
  system: &'a Ltx,
  notes: &'a mut Vec<DefinitionImportNote>,
  /// The keys already noted, as many creatures share a section.
  noted: BTreeSet<(String, String)>,
}

impl<'a> CreatureSections<'a> {
  /// The sections of `system`, noting to `notes`.
  pub(crate) fn new(system: &'a Ltx, notes: &'a mut Vec<DefinitionImportNote>) -> Self {
    Self {
      system,
      notes,
      noted: BTreeSet::new(),
    }
  }

  pub(crate) fn get(&self, name: &str) -> Option<&'a Section> {
    self.system.section(name)
  }

  /// Returns the section `key` of creature section `name` names, noting one that is missing with the `effect` of it.
  pub(crate) fn find_named(&mut self, name: &str, section: &Section, key: &str, effect: &str) -> Option<&'a Section> {
    let target: &str = section.get(key)?.trim();
    let found: Option<&'a Section> = self.get(target);

    if found.is_none() {
      self.note(name, key, &format!("names [{target}], which is missing, so {effect}"));
    }

    found
  }

  /// Returns the number of `key` in `section`, named `name`, which X-Ray requires, noting it where it is taken as
  /// `fallback`.
  pub(crate) fn require(&mut self, name: &str, section: &Section, key: &str, fallback: f32) -> f32 {
    section.get_f32(key).unwrap_or_else(|| {
      self.note(name, key, &format!("is missing, so it is written as {fallback}"));

      fallback
    })
  }

  /// Notes `key` of section `name` once, however many creatures share it.
  pub(crate) fn note(&mut self, name: &str, key: &str, message: &str) {
    if self.noted.insert((String::from(name), String::from(key))) {
      self.notes.push(DefinitionImportNote::of_key(name, key, message));
    }
  }

  /// Notes section `name` as a whole.
  pub(crate) fn note_section(&mut self, name: &str, message: &str) {
    self.notes.push(DefinitionImportNote::of_section(name, message));
  }
}
