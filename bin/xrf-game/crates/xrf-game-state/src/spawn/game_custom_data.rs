use std::sync::Arc;

use xray_spawn::{SpawnId, SpawnPlacedObjects};
use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_game_objects::ObjectRecord;

use crate::spawn::spawn_id_index::SpawnIdIndex;
use crate::spawn::spawned_custom_data::SpawnedCustomData;

/// Custom data of every object, as `CSE_ALifeObject::spawn_ini` finds it: the spawn packet's text, else the file its
/// section names under `custom_data`.
///
/// Files are read at the start, so rules touch no file in play. A packet's text is parsed on first use and then shared;
/// since it depends only on the tree and the spawn id, the time of parsing does not matter.
#[derive(Debug)]
pub(crate) struct GameCustomData {
  /// Custom data text of spawn objects by spawn id.
  spawned: SpawnIdIndex<SpawnedCustomData>,
  /// Texts parsed so far by spawn id: the config, or the parse error.
  parsed: HashMap<SpawnId, Result<Arc<ConfigFile>, Arc<str>>>,
  /// Custom data file path by section.
  sections: HashMap<String, String>,
  /// Files by path, each read once: the config, or the read error.
  files: HashMap<String, Result<Arc<ConfigFile>, String>>,
}

impl Default for GameCustomData {
  /// Creates an empty index.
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
  /// Section key naming the custom data file of objects created from the section.
  const SECTION_KEY: &'static str = "custom_data";

  /// Indexes the custom data of `placed` spawn objects by spawn id, and reads the section files as [`Self::new`] does.
  pub(crate) fn of_spawn(placed: &SpawnPlacedObjects, configs: &dyn ConfigSource) -> Self {
    let spawned = placed
      .objects
      .iter()
      .filter_map(|placed| SpawnedCustomData::of_object(&placed.object));

    Self::new(spawned, configs)
  }

  /// Indexes `spawned` texts by spawn id, unparsed, and reads each file named by a section of `system.ltx` once.
  ///
  /// A file that does not read is logged at debug level and kept as its error for the rule that needs it, because a
  /// tree may name files for sections no object uses.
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

  /// Returns the custom data of `record`: its packet's text, parsed on first use, else its section's file. `None` when
  /// it has none or the text does not parse.
  pub(crate) fn get(&mut self, record: &ObjectRecord) -> Option<Arc<ConfigFile>> {
    match self.get_spawned(record.spawn_id) {
      Some(parsed) => parsed.ok(),
      None => self.find_section(&record.section).cloned(),
    }
  }

  /// Returns the parsed packet text of spawn object `spawn_id`, or its parse error; `None` for a created object or one
  /// without custom data.
  ///
  /// The text is parsed on first use. An error is logged at debug level once and kept.
  pub(crate) fn get_spawned(&mut self, spawn_id: SpawnId) -> Option<Result<Arc<ConfigFile>, Arc<str>>> {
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

  /// Returns the path of the custom data file `section` names, if any.
  pub(crate) fn find_section_path(&self, section: &str) -> Option<&str> {
    self.sections.get(section).map(String::as_str)
  }

  /// Returns the file at `path`, or its read error; `None` for a path no section names.
  pub(crate) fn find_file(&self, path: &str) -> Option<Result<&Arc<ConfigFile>, &str>> {
    self.files.get(path).map(|read| read.as_ref().map_err(String::as_str))
  }

  /// Returns the custom data file of `section`; `None` when it names none or the file does not read.
  pub(crate) fn find_section(&self, section: &str) -> Option<&Arc<ConfigFile>> {
    self.find_file(self.find_section_path(section)?)?.ok()
  }

  /// Drops the parsed texts, keeping the texts themselves and the section files.
  pub(crate) fn clear(&mut self) {
    self.parsed.clear();
  }

  /// Returns the number of packet texts parsed so far, including failed ones.
  #[cfg(test)]
  pub(crate) fn count_parsed(&self) -> usize {
    self.parsed.len()
  }
}
