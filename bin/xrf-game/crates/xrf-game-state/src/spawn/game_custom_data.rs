use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_game_objects::{ObjectRecord, PlacementKey, Placements};

use crate::spawn::placed_custom_data::PlacedCustomData;

/// Custom data of every object, as `CSE_ALifeObject::spawn_ini` finds it: the placed object's own text, else the file
/// its section names under `custom_data`.
///
/// Files are read at the start, so rules touch no file in play. A placed object's text is parsed on first use and then
/// shared; since it depends only on the placement, the time of parsing does not matter.
#[derive(Debug, Default)]
pub(crate) struct GameCustomData {
  /// Custom data text of placed objects.
  placed: HashMap<PlacementKey, PlacedCustomData>,
  /// Texts parsed so far: the config, or the parse error.
  parsed: HashMap<PlacementKey, Result<Arc<ConfigFile>, Arc<str>>>,
  /// Custom data file path by section.
  sections: HashMap<String, String>,
  /// Files by path, each read once: the config, or the read error.
  files: HashMap<String, Result<Arc<ConfigFile>, String>>,
}

impl GameCustomData {
  /// Section key naming the custom data file of objects created from the section.
  const SECTION_KEY: &'static str = "custom_data";

  /// Keeps the custom data of the objects of `placements`, and reads the section files as [`Self::new`] does.
  pub(crate) fn of_placements(placements: &Placements, configs: &dyn ConfigSource) -> Self {
    let placed = placements
      .iter()
      .filter_map(|placement| Some((placement.key.clone(), PlacedCustomData::of_placement(placement)?)));

    Self::new(placed, configs)
  }

  /// Keeps the texts of `placed` objects, unparsed, and reads each file named by a section of `system.ltx` once.
  ///
  /// A file that does not read is logged at debug level and kept as its error for the rule that needs it, because a
  /// tree may name files for sections no object uses.
  pub(crate) fn new(
    placed: impl IntoIterator<Item = (PlacementKey, PlacedCustomData)>,
    configs: &dyn ConfigSource,
  ) -> Self {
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
      placed: placed.into_iter().collect(),
      parsed: HashMap::default(),
      sections,
      files,
    }
  }

  /// Returns the custom data of `record`: its own text, parsed on first use, else its section's file. `None` when it
  /// has none or the text does not parse.
  pub(crate) fn get(&mut self, record: &ObjectRecord) -> Option<Arc<ConfigFile>> {
    match record.placement.as_ref().and_then(|key| self.get_placed(key)) {
      Some(parsed) => parsed.ok(),
      None => self.find_section(&record.section).cloned(),
    }
  }

  /// Returns the parsed text of the object placed as `key`, or its parse error; `None` for one without any.
  ///
  /// The text is parsed on first use. An error is logged at debug level once and kept.
  pub(crate) fn get_placed(&mut self, key: &PlacementKey) -> Option<Result<Arc<ConfigFile>, Arc<str>>> {
    let placed: &PlacedCustomData = self.placed.get(key)?;
    let parsed: &Result<Arc<ConfigFile>, Arc<str>> = self.parsed.entry(key.clone()).or_insert_with(|| {
      ConfigFile::parse(&placed.name, &placed.text)
        .map(Arc::new)
        .map_err(|error| {
          log::debug!("Custom data of '{}' does not parse: {error}", placed.name);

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

  /// Returns the number of texts parsed so far, including failed ones.
  #[cfg(test)]
  pub(crate) fn count_parsed(&self) -> usize {
    self.parsed.len()
  }
}
