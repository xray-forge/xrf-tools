use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_game_config::{ConfigFile, ConfigSource};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry, PlacementKey, Placements, StoryId};

use crate::spawn::entity::game_entities::GameEntities;
use crate::spawn::placed_custom_data::PlacedCustomData;
use crate::spawn::story_object::StoryObject;

/// Custom data of every object, as `CSE_ALifeObject::spawn_ini` finds it: the placed object's own text, else the file
/// its entity names.
///
/// Files are read at the start, so rules touch no file in play. A placed object's text is parsed on first use and then
/// shared; since it depends only on the placement, the time of parsing does not matter.
#[derive(Debug, Default)]
pub(crate) struct GameCustomData {
  /// Custom data text of placed objects: those of the whole world, and those of the level played.
  placed: HashMap<PlacementKey, PlacedCustomData>,
  /// Keys in `placed` of the objects of the level played.
  level_keys: Vec<PlacementKey>,
  /// Texts parsed so far: the config, or the parse error.
  parsed: HashMap<PlacementKey, Result<Arc<ConfigFile>, Arc<str>>>,
  /// Entities, which name the files and give story ids.
  entities: Arc<GameEntities>,
  /// Files by path, each read once: the config, or the read error.
  files: HashMap<String, Result<Arc<ConfigFile>, String>>,
}

impl GameCustomData {
  /// Keeps the custom data of the objects of `placements`, and reads the files of `entities` as [`Self::new`] does.
  pub(crate) fn of_placements(
    placements: &Placements,
    entities: &Arc<GameEntities>,
    configs: &dyn ConfigSource,
  ) -> Self {
    Self::new(Self::list_placed(placements), entities, configs)
  }

  /// Keeps the custom data of the objects of `placements`, those of the level entered, in place of the level left.
  pub(crate) fn enter_level(&mut self, placements: &Placements) {
    for key in self.level_keys.drain(..) {
      self.placed.remove(&key);
      self.parsed.remove(&key);
    }

    for (key, text) in Self::list_placed(placements) {
      self.level_keys.push(key.clone());
      self.placed.insert(key, text);
    }
  }

  /// Lists the texts of `placements` by key.
  fn list_placed(placements: &Placements) -> impl Iterator<Item = (PlacementKey, PlacedCustomData)> {
    placements
      .iter()
      .filter_map(|placement| Some((placement.key.clone(), PlacedCustomData::of_placement(placement)?)))
  }

  /// Keeps the texts of `placed` objects, unparsed, and reads each file that one of `entities` names once.
  ///
  /// A file that does not read is logged at debug level and kept as its error for the rule that needs it, because a
  /// tree may name files for entities no object is of.
  pub(crate) fn new(
    placed: impl IntoIterator<Item = (PlacementKey, PlacedCustomData)>,
    entities: &Arc<GameEntities>,
    configs: &dyn ConfigSource,
  ) -> Self {
    let mut files: HashMap<String, Result<Arc<ConfigFile>, String>> = HashMap::default();

    for (name, path) in entities
      .iter()
      .filter_map(|(name, entity)| Some((name, entity.custom_data.as_ref()?)))
    {
      files.entry(path.clone()).or_insert_with(|| {
        configs.read_file(path).map(Arc::new).map_err(|error| {
          log::debug!("Custom data file '{path}' of entity '{name}' does not read: {error}");

          error.to_string()
        })
      });
    }

    Self {
      placed: placed.into_iter().collect(),
      level_keys: Vec::new(),
      parsed: HashMap::default(),
      entities: Arc::clone(entities),
      files,
    }
  }

  /// Returns the custom data of `record`: its own text, parsed on first use, else its entity's file. `None` when it
  /// has none or the text does not parse.
  pub(crate) fn get(&mut self, record: &ObjectRecord) -> Option<Arc<ConfigFile>> {
    match record.placement.as_ref().and_then(|key| self.get_placed(key)) {
      Some(parsed) => parsed.ok(),
      None => self.find_entity_file(&record.entity).cloned(),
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

  /// Returns the path of the custom data file that `entity` names, if any.
  pub(crate) fn find_entity_path(&self, entity: &EntityName) -> Option<&str> {
    self.entities.get(entity)?.custom_data.as_deref()
  }

  /// Returns the file at `path`, or its read error; `None` for a path no entity names.
  pub(crate) fn find_file(&self, path: &str) -> Option<Result<&Arc<ConfigFile>, &str>> {
    self.files.get(path).map(|read| read.as_ref().map_err(String::as_str))
  }

  /// Returns the custom data file of `entity`; `None` when it names none or the file does not read.
  pub(crate) fn find_entity_file(&self, entity: &EntityName) -> Option<&Arc<ConfigFile>> {
    self.find_file(self.find_entity_path(entity)?)?.ok()
  }

  /// Names those of `ids` in `objects` that have no story id by what their entities give, and returns how many got one.
  ///
  /// An object whose story id another has is logged and left without one.
  pub(crate) fn give_story_ids(&self, objects: &mut ObjectRegistry, ids: &[ObjectId]) -> usize {
    let mut given: usize = 0;

    for id in ids {
      let Some((record, story_id)) = objects
        .get_records()
        .get(*id)
        .filter(|record| record.story_id.is_none())
        .and_then(|record| Some((record, self.find_story_id(record)?)))
      else {
        continue;
      };

      if let Some(other) = objects.find_by_story_id(story_id.as_str()) {
        log::warn!(
          "Object {id} of entity '{}' gets no story id, as object {other} already has its '{story_id}'",
          record.entity
        );
      } else if objects.set_story_id(*id, story_id) {
        given += 1;
      }
    }

    given
  }

  /// Returns the story ids that entities give their objects, in their custom data files or by themselves.
  pub(crate) fn list_story_ids(&self) -> Vec<StoryId> {
    let of_files = self
      .files
      .values()
      .filter_map(|file| StoryObject::read_story_id(file.as_ref().ok()?));
    let own = self
      .entities
      .iter()
      .filter_map(|(_, entity)| StoryObject::create_story_id(entity.story_id.as_deref()?));

    of_files.chain(own).collect()
  }

  /// Returns the story id that its entity gives the object of `record`: the one in the custom data file, else its own
  /// (`registerObjectStoryLinks`).
  ///
  /// A placed object's own text replaces the file, even without a name in it, and that name is in the placement.
  fn find_story_id(&self, record: &ObjectRecord) -> Option<StoryId> {
    let has_own_text: bool = record
      .placement
      .as_ref()
      .is_some_and(|key| self.placed.contains_key(key));
    let of_file: Option<StoryId> = (!has_own_text)
      .then(|| self.find_entity_file(&record.entity))
      .flatten()
      .and_then(|file| StoryObject::read_story_id(file));

    of_file.or_else(|| StoryObject::create_story_id(self.entities.get(&record.entity)?.story_id.as_deref()?))
  }

  /// Drops the parsed texts, keeping the texts themselves and the files.
  pub(crate) fn clear(&mut self) {
    self.parsed.clear();
  }

  /// Returns the number of texts parsed so far, including failed ones.
  #[cfg(test)]
  pub(crate) fn count_parsed(&self) -> usize {
    self.parsed.len()
  }
}
