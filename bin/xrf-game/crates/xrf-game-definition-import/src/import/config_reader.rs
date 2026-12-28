use std::cell::RefCell;

use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_ltx::{Ltx, Section, fold_section_name};

use crate::import::config_section::ConfigSection;
use crate::import::definition_import_note::DefinitionImportNote;

/// Sections of a resolved `system.ltx` as an import reads them, with the keys it read of each.
///
/// A key that an import does not read would be lost without a word, so [`Self::list_unread`] notes it.
#[derive(Debug)]
pub(crate) struct ConfigReader<'a> {
  system: &'a Ltx,
  /// Each section under its stored name.
  sections: HashMap<&'a str, &'a Section>,
  /// Keys read of each section opened. A cell, since many sections are held and read at a time.
  read: RefCell<BTreeMap<String, BTreeSet<String>>>,
  /// Notes of values that are not what their key takes, each key of a section once, in the order read.
  malformed: RefCell<Vec<DefinitionImportNote>>,
}

impl<'a> ConfigReader<'a> {
  /// Keys that attach X-Ray's own code to an object, which nothing outside that engine can use: its collision form, its
  /// Lua binder, its update schedule and the inputs of its evaluation functions.
  const ENGINE_KEYS: [&'static str; 11] = [
    "GroupControlSection",
    "Human",
    "Scheduled",
    "cform",
    "ef_creature_type",
    "ef_detector_type",
    "ef_equipment_type",
    "ef_main_weapon_type",
    "ef_weapon_type",
    "scheduled",
    "script_binding",
  ];

  pub(crate) fn new(system: &'a Ltx) -> Self {
    Self {
      system,
      sections: system.iter().collect(),
      read: RefCell::default(),
      malformed: RefCell::default(),
    }
  }

  /// Returns the config itself. A section taken from it is not opened, so its keys are not noted.
  pub(crate) fn get_system(&self) -> &'a Ltx {
    self.system
  }

  /// Opens the section `name`, spelled in any case.
  pub(crate) fn find(&'a self, name: &str) -> Option<ConfigSection<'a>> {
    let (&name, &section) = self
      .sections
      .get_key_value(name)
      .or_else(|| self.sections.get_key_value(&*fold_section_name(name)))?;

    self.read.borrow_mut().entry(String::from(name)).or_default();

    Some(ConfigSection::new(self, name, section))
  }

  /// Counts `key` of the opened section `name` as read.
  pub(crate) fn mark(&self, name: &str, key: &str) {
    if let Some(keys) = self.read.borrow_mut().get_mut(name) {
      keys.insert(String::from(key));
    }
  }

  /// Notes that the value of `key` in the section `name` is not what it takes, which `message` says.
  pub(crate) fn note_malformed(&self, name: &str, key: &str, message: String) {
    let note: DefinitionImportNote = DefinitionImportNote::of_key(name, key, message);
    let mut notes = self.malformed.borrow_mut();

    if !notes.contains(&note) {
      notes.push(note);
    }
  }

  /// Takes the notes of malformed values.
  pub(crate) fn take_malformed(&self) -> Vec<DefinitionImportNote> {
    self.malformed.take()
  }

  /// Returns a note for each opened section with keys that nothing read, except [`Self::ENGINE_KEYS`] and the SDK's own
  /// (`$`).
  ///
  /// A key is listed once, at the first section, with the number of sections it is unread in.
  pub(crate) fn list_unread(&self) -> Vec<DefinitionImportNote> {
    let read = self.read.borrow();
    let mut unread: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut counts: HashMap<&str, usize> = HashMap::new();

    for (name, section) in self.system {
      let Some(keys) = read.get(name) else {
        continue;
      };
      let mut firsts: Vec<&str> = Vec::new();

      for (key, _) in section {
        if keys.contains(key) || key.starts_with('$') || Self::ENGINE_KEYS.contains(&key) {
          continue;
        }

        let count: &mut usize = counts.entry(key).or_default();

        if *count == 0 {
          firsts.push(key);
        }

        *count += 1;
      }

      if !firsts.is_empty() {
        unread.push((name, firsts));
      }
    }

    unread
      .into_iter()
      .map(|(name, keys)| {
        let keys: Vec<String> = keys
          .into_iter()
          .map(|key| match counts[key] {
            1 => String::from(key),
            count => format!("{key} ({count} sections)"),
          })
          .collect();

        DefinitionImportNote::of_section(name, &format!("nothing is imported of {}", keys.join(", ")))
      })
      .collect()
  }
}
