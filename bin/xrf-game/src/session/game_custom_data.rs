use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_game_objects::ObjectRecord;
use xrf_spawn::{AlifeObject, SpawnPlacedObjects};

use crate::visual::spawn_id_index::SpawnIdIndex;

/// Every object's custom data, as `CSE_ALifeObject::spawn_ini` gives it: a spawn object's packet's, else the file its
/// section names under `custom_data`. Kept apart from the spawn A-Life takes over, and read at the start, so the rules
/// reading it in play touch no file.
#[derive(Debug)]
pub struct GameCustomData {
  /// Spawn objects' custom data text by spawn id, parsed when asked.
  spawned: SpawnIdIndex<(u16, String)>,
  /// The custom data file path each section names, by section.
  sections: HashMap<String, String>,
  /// Each path a section names, read once: its file, or why it does not read.
  files: HashMap<String, Result<ConfigFile, String>>,
}

impl Default for GameCustomData {
  /// Holds no object's custom data.
  fn default() -> Self {
    Self {
      spawned: SpawnIdIndex::new([], |(spawn_id, _)| *spawn_id),
      sections: HashMap::default(),
      files: HashMap::default(),
    }
  }
}

impl GameCustomData {
  /// Section key naming the custom data file of an object created from the section.
  const SECTION_KEY: &'static str = "custom_data";

  /// Indexes the custom data of `placed` spawn objects by spawn id, and reads through `configs` the file each section of
  /// its `system.ltx` names, each path once. A file that does not read is said at debug level and kept as its error,
  /// for the rule that needs it to tell: a tree may name files for sections nothing is made from.
  pub(crate) fn of_spawn(placed: &SpawnPlacedObjects, configs: &dyn ConfigSource) -> Self {
    let system: &ConfigFile = configs.get_system();
    let mut sections: HashMap<String, String> = HashMap::default();
    let mut files: HashMap<String, Result<ConfigFile, String>> = HashMap::default();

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
        configs.read_file(path).map_err(|error| {
          log::debug!("Custom data file '{path}' of section '{name}' does not read: {error}");

          error.to_string()
        })
      });
      sections.insert(String::from(name), String::from(path));
    }

    Self {
      spawned: SpawnIdIndex::new(
        placed.objects.iter().filter_map(|placed| {
          let object: &AlifeObject = &placed.object;

          Some((object.header.spawn_id, object.inherited.get_custom_data()?.clone()))
        }),
        |(spawn_id, _)| *spawn_id,
      ),
      sections,
      files,
    }
  }

  /// Returns the custom data text spawn object `spawn_id`'s packet holds; `None` for a created object or one holding
  /// none.
  pub(crate) fn find_spawned(&self, spawn_id: u16) -> Option<&str> {
    self.spawned.find(spawn_id).map(|(_, text)| text.as_str())
  }

  /// Returns the path of the custom data file `section` names; `None` for a section naming none.
  pub(crate) fn find_section_path(&self, section: &str) -> Option<&str> {
    self.sections.get(section).map(String::as_str)
  }

  /// Returns the file at `path` a section names, or why it does not read; `None` for a path no section names.
  pub(crate) fn find_file(&self, path: &str) -> Option<Result<&ConfigFile, &str>> {
    self.files.get(path).map(|read| read.as_ref().map_err(String::as_str))
  }

  /// Returns the custom data file `section` names; `None` for a section naming none or a file that does not read.
  pub(crate) fn find_section(&self, section: &str) -> Option<&ConfigFile> {
    self.find_file(self.find_section_path(section)?)?.ok()
  }

  /// Returns `record`'s custom data: its packet's text parsed, else its section's file. `None` for an object having
  /// none, and for text that does not parse, said at debug level.
  pub(crate) fn read(&self, record: &ObjectRecord) -> Option<ConfigFile> {
    let Some(text) = self.find_spawned(record.spawn_id) else {
      return self.find_section(&record.section).cloned();
    };

    if text.trim().is_empty() {
      return None;
    }

    let parsed: XrfResult<ConfigFile> = ConfigFile::parse(&record.name, text);

    parsed
      .inspect_err(|error| log::debug!("Custom data of '{}' does not parse: {error}", record.name))
      .ok()
  }
}
