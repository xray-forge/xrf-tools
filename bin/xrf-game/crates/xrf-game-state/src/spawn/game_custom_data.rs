use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_game_objects::ObjectRecord;
use xrf_spawn::SpawnPlacedObjects;

use crate::spawn::spawn_id_index::SpawnIdIndex;
use crate::spawn::spawned_custom_data::SpawnedCustomData;

/// Every object's custom data, as `CSE_ALifeObject::spawn_ini` gives it: a spawn object's packet's, else the file its
/// section names under `custom_data`. Kept apart from the spawn A-Life takes over, and every file read at the start, so
/// the rules reading it in play touch no file. Each packet's text is parsed the first time it is asked for
/// ([`Self::get`]) and shared from then on, as each file is: an entry depends only on the tree and its spawn id or
/// section, so a text parsed early or late reads alike.
#[derive(Debug)]
pub(crate) struct GameCustomData {
  /// Spawn objects' custom data text by spawn id, kept for parsing when asked.
  spawned: SpawnIdIndex<SpawnedCustomData>,
  /// Each spawn object's text asked for, by spawn id, parsed once: its config, or why it does not parse.
  parsed: HashMap<u16, Result<Arc<ConfigFile>, Arc<str>>>,
  /// The custom data file path each section names, by section.
  sections: HashMap<String, String>,
  /// Each path a section names, read once: its file, or why it does not read.
  files: HashMap<String, Result<Arc<ConfigFile>, String>>,
}

impl Default for GameCustomData {
  /// Holds no object's custom data.
  fn default() -> Self {
    Self {
      spawned: SpawnIdIndex::new([], |spawned: &SpawnedCustomData| spawned.spawn_id),
      parsed: HashMap::default(),
      sections: HashMap::default(),
      files: HashMap::default(),
    }
  }
}

impl GameCustomData {
  /// Section key naming the custom data file of an object created from the section.
  const SECTION_KEY: &'static str = "custom_data";

  /// Indexes the custom data of `placed` spawn objects by spawn id, and reads the section files as [`Self::new`] does.
  pub(crate) fn of_spawn(placed: &SpawnPlacedObjects, configs: &dyn ConfigSource) -> Self {
    let spawned = placed
      .objects
      .iter()
      .filter_map(|placed| SpawnedCustomData::of_object(&placed.object));

    Self::new(spawned, configs)
  }

  /// Indexes `spawned` texts by spawn id, unparsed, and reads through `configs` the file each section of its
  /// `system.ltx` names, each path once. A file that does not read is said at debug level and kept as its error, for
  /// the rule that needs it to tell: a tree may name files for sections nothing is made from.
  pub(crate) fn new(spawned: impl IntoIterator<Item = SpawnedCustomData>, configs: &dyn ConfigSource) -> Self {
    let system: &ConfigFile = configs.get_system();
    let mut sections: HashMap<String, String> = HashMap::default();
    let mut files: HashMap<String, Result<Arc<ConfigFile>, String>> = HashMap::default();

    for name in system.get_section_names() {
      let Some(path) = system
        .get_ltx()
        .section(name)
        .and_then(|section| section.get(Self::SECTION_KEY))
        .map(str::trim)
        .filter(|path| !path.is_empty())
      else {
        continue;
      };
      files.entry(String::from(path)).or_insert_with(|| {
        configs.read_file(path).map(Arc::new).map_err(|error| {
          log::debug!("Custom data file '{path}' of section '{name}' does not read: {error}");

          error.to_string()
        })
      });
      sections.insert(String::from(name), String::from(path));
    }

    Self {
      spawned: SpawnIdIndex::new(spawned, |spawned| spawned.spawn_id),
      parsed: HashMap::default(),
      sections,
      files,
    }
  }

  /// Returns `record`'s custom data: its packet's text parsed, else its section's file; `None` for an object having
  /// none and for text that does not parse. A packet's text is parsed the first time it is asked for and shared after.
  pub(crate) fn get(&mut self, record: &ObjectRecord) -> Option<Arc<ConfigFile>> {
    match self.get_spawned(record.spawn_id) {
      Some(parsed) => parsed.ok(),
      None => self.find_section(&record.section).cloned(),
    }
  }

  /// Returns spawn object `spawn_id`'s packet text parsed, or why it does not parse; `None` for a created object or one
  /// holding none. The text is parsed the first time it is asked for; one that does not parse is said at debug level
  /// and kept as its error, so it is neither parsed nor said again.
  pub(crate) fn get_spawned(&mut self, spawn_id: u16) -> Option<Result<Arc<ConfigFile>, Arc<str>>> {
    let spawned: &SpawnedCustomData = self.spawned.find(spawn_id)?;
    let parsed: &Result<Arc<ConfigFile>, Arc<str>> = self.parsed.entry(spawn_id).or_insert_with(|| {
      ConfigFile::parse(&spawned.name, &spawned.text)
        .map(Arc::new)
        .map_err(|error| {
          log::debug!("Custom data of '{}' does not parse: {error}", spawned.name);

          Arc::from(error.to_string())
        })
    });

    Some(parsed.clone())
  }

  /// Returns the path of the custom data file `section` names, read at the start as every section file is; `None` for
  /// a section naming none.
  pub(crate) fn find_section_path(&self, section: &str) -> Option<&str> {
    self.sections.get(section).map(String::as_str)
  }

  /// Returns the file at `path` a section names, or why it does not read; `None` for a path no section names.
  pub(crate) fn find_file(&self, path: &str) -> Option<Result<&Arc<ConfigFile>, &str>> {
    self.files.get(path).map(|read| read.as_ref().map_err(String::as_str))
  }

  /// Returns the custom data file `section` names; `None` for a section naming none or a file that does not read.
  pub(crate) fn find_section(&self, section: &str) -> Option<&Arc<ConfigFile>> {
    self.find_file(self.find_section_path(section)?)?.ok()
  }

  /// Forgets every text parsed, keeping the texts and the section files, as a new index over them holds.
  pub(crate) fn clear(&mut self) {
    self.parsed.clear();
  }

  /// Returns how many packet texts were parsed, each once, whether they parse or not.
  #[cfg(test)]
  pub(crate) fn count_parsed(&self) -> usize {
    self.parsed.len()
  }
}
